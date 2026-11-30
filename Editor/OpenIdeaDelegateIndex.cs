using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using UnityEditor.Compilation;
using Assembly = System.Reflection.Assembly;
using UnityEngine;

namespace Packages.OpenIdea.Editor
{
  /// <summary>
  /// Writes <c>Library/OpenIDEA/delegates.json</c>: for every public method (and event) of Unity's and the
  /// project's assemblies that takes a delegate, the delegate's parameters. OpenIDEA's C# language server
  /// does not tell plugins the type an argument expects, so the Unity Shaders plugin reads this file to
  /// offer <c>(renderer, root) =&gt; { }</c>, matching methods and a new method inside
  /// <c>renderer.RegisterUIReloadCallback(|)</c> and after <c>button.clicked +=</c>.
  /// Rebuilt only when an assembly changed.
  /// </summary>
  internal static class OpenIdeaDelegateIndex
  {
    private const int Version = 1;
    private static int s_Building;
    internal static string IndexPath(string projectDirectory) => Path.Combine(projectDirectory, "Library", "OpenIDEA", "delegates.json");

    private static readonly string[] Prefixes = { "UnityEngine", "UnityEditor", "Unity." };

    private sealed class Signature
    {
      public string Delegate;
      public int Index;
      public string[] Generics;
      public (string type, string name)[] Parameters;
      public string Returns;

      public string Key => $"{Index}|{Delegate}|{Returns}|{string.Join(",", Parameters.Select(p => p.type + " " + p.name))}";
    }

    /// <summary>Rebuilds the index in the background when Unity's or the project's assemblies changed.</summary>
    internal static void Refresh(string projectDirectory)
    {
      Assembly[] assemblies;
      try
      {
        // The project's own assemblies (Assembly-CSharp, asmdefs under Assets). Assembly.Location is empty in
        // Unity 7000, so they are found by name.
        var project = new HashSet<string>(CompilationPipeline.GetAssemblies()
          .Where(a => a.sourceFiles.Any(f => f.StartsWith("Assets/", StringComparison.Ordinal)))
          .Select(a => a.name));
        assemblies = AppDomain.CurrentDomain.GetAssemblies()
          .Where(a => !a.IsDynamic && (Prefixes.Any(p => a.GetName().Name.StartsWith(p, StringComparison.Ordinal)) || project.Contains(a.GetName().Name)))
          .OrderBy(a => a.GetName().Name, StringComparer.Ordinal)
          .ToArray();
      }
      catch (Exception e)
      {
        Debug.LogWarning($"[OpenIDEA] Could not list assemblies for the delegate index: {e.Message}");
        return;
      }

      var stamp = Fnv1a(string.Join(";", assemblies.Select(a => a.GetName().Name + ":" + a.ManifestModule.ModuleVersionId))) + ":" + Version;
      var path = IndexPath(projectDirectory);
      if (File.Exists(path) && ReadStamp(path) == stamp)
        return;

      // Initialize runs more than once per domain reload: one build at a time.
      if (Interlocked.Exchange(ref s_Building, 1) == 1)
        return;
      Task.Run(() =>
      {
        try
        {
          var json = Build(assemblies, stamp);
          Directory.CreateDirectory(Path.GetDirectoryName(path));
          var tmp = path + "." + Guid.NewGuid().ToString("N") + ".tmp";
          File.WriteAllText(tmp, json, new UTF8Encoding(false));
          if (File.Exists(path))
            File.Delete(path);
          File.Move(tmp, path);
        }
        catch (Exception e)
        {
          Debug.LogWarning($"[OpenIDEA] Could not write the delegate index: {e.Message}");
        }
        finally
        {
          Interlocked.Exchange(ref s_Building, 0);
        }
      });
    }

    /// <summary>A hash that stays the same across runs (string.GetHashCode is randomized on CoreCLR).</summary>
    private static string Fnv1a(string text)
    {
      var hash = 14695981039346656037UL;
      foreach (var c in text)
      {
        hash ^= c;
        hash *= 1099511628211UL;
      }
      return hash.ToString("x16");
    }

    /// <summary>The <c>"stamp"</c> at the start of an existing index.</summary>
    private static string ReadStamp(string path)
    {
      try
      {
        using (var reader = new StreamReader(path))
        {
          var head = new char[128];
          var n = reader.Read(head, 0, head.Length);
          var text = new string(head, 0, n);
          const string key = "\"stamp\":\"";
          var start = text.IndexOf(key, StringComparison.Ordinal);
          if (start < 0) return null;
          start += key.Length;
          var end = text.IndexOf('"', start);
          return end < 0 ? null : text.Substring(start, end - start);
        }
      }
      catch (Exception)
      {
        return null;
      }
    }

    private static string Build(IEnumerable<Assembly> assemblies, string stamp)
    {
      var methods = new SortedDictionary<string, Dictionary<string, Signature>>(StringComparer.Ordinal);
      var events = new SortedDictionary<string, Dictionary<string, Signature>>(StringComparer.Ordinal);
      foreach (var assembly in assemblies)
      {
        Type[] types;
        try { types = assembly.GetExportedTypes(); }
        catch (Exception) { continue; }

        foreach (var type in types)
        {
          const BindingFlags flags = BindingFlags.Public | BindingFlags.Instance | BindingFlags.Static | BindingFlags.DeclaredOnly;
          MethodInfo[] typeMethods;
          EventInfo[] typeEvents;
          try
          {
            typeMethods = type.GetMethods(flags);
            typeEvents = type.GetEvents(flags);
          }
          catch (Exception) { continue; }

          foreach (var method in typeMethods)
          {
            if (method.IsSpecialName) continue;
            ParameterInfo[] parameters;
            try { parameters = method.GetParameters(); }
            catch (Exception) { continue; }
            var extension = method.IsStatic && method.IsDefined(typeof(ExtensionAttribute), false);
            var generics = method.IsGenericMethodDefinition ? method.GetGenericArguments().Select(g => g.Name).ToArray() : Array.Empty<string>();
            for (var i = 0; i < parameters.Length; i++)
            {
              var signature = Describe(parameters[i].ParameterType, extension ? i - 1 : i, generics);
              if (signature != null && signature.Index >= 0)
                Add(methods, method.Name, signature);
            }
          }

          foreach (var ev in typeEvents)
          {
            Signature signature;
            try { signature = Describe(ev.EventHandlerType, 0, Array.Empty<string>()); }
            catch (Exception) { continue; }
            if (signature != null)
              Add(events, ev.Name, signature);
          }
        }
      }

      var sb = new StringBuilder();
      sb.Append("{\"stamp\":\"").Append(stamp).Append("\",\"version\":").Append(Version);
      Write(sb, "methods", methods);
      Write(sb, "events", events);
      sb.Append("}\n");
      return sb.ToString();
    }

    private static void Add(IDictionary<string, Dictionary<string, Signature>> table, string name, Signature signature)
    {
      if (!table.TryGetValue(name, out var list))
        table[name] = list = new Dictionary<string, Signature>();
      list[signature.Key] = signature;
    }

    /// <summary>The delegate behind a parameter type, or null when it is not a delegate.</summary>
    private static Signature Describe(Type type, int index, string[] generics)
    {
      if (type.IsByRef) type = type.GetElementType();
      if (type == null || !typeof(Delegate).IsAssignableFrom(type) || type == typeof(Delegate) || type == typeof(MulticastDelegate))
        return null;
      var invoke = type.GetMethod("Invoke");
      if (invoke == null) return null;
      return new Signature
      {
        Delegate = Name(type),
        Index = index,
        Generics = generics,
        Parameters = invoke.GetParameters().Select(p => (Name(p.ParameterType), string.IsNullOrEmpty(p.Name) ? "arg" : p.Name)).ToArray(),
        Returns = Name(invoke.ReturnType),
      };
    }

    private static readonly Dictionary<Type, string> Aliases = new Dictionary<Type, string>
    {
      { typeof(void), "void" }, { typeof(bool), "bool" }, { typeof(byte), "byte" }, { typeof(sbyte), "sbyte" },
      { typeof(short), "short" }, { typeof(ushort), "ushort" }, { typeof(int), "int" }, { typeof(uint), "uint" },
      { typeof(long), "long" }, { typeof(ulong), "ulong" }, { typeof(float), "float" }, { typeof(double), "double" },
      { typeof(decimal), "decimal" }, { typeof(char), "char" }, { typeof(string), "string" }, { typeof(object), "object" },
    };

    /// <summary>The type as C# source names it, without namespaces: <c>List&lt;int&gt;</c>, <c>float[]</c>.</summary>
    private static string Name(Type type)
    {
      if (type.IsByRef) return "ref " + Name(type.GetElementType());
      if (type.IsArray) return Name(type.GetElementType()) + "[" + new string(',', type.GetArrayRank() - 1) + "]";
      if (Aliases.TryGetValue(type, out var alias)) return alias;
      if (type.IsGenericParameter) return type.Name;
      var underlying = Nullable.GetUnderlyingType(type);
      if (underlying != null) return Name(underlying) + "?";
      var name = type.Name;
      var tick = name.IndexOf('`');
      if (tick >= 0) name = name.Substring(0, tick);
      if (!type.IsGenericType) return name;
      // Only this type's own arguments (a nested type also lists its outer type's).
      var all = type.GetGenericArguments();
      var own = tick >= 0 ? int.Parse(type.Name.Substring(tick + 1)) : 0;
      var args = all.Skip(all.Length - own).Select(Name);
      return own == 0 ? name : name + "<" + string.Join(", ", args) + ">";
    }

    private static void Write(StringBuilder sb, string key, SortedDictionary<string, Dictionary<string, Signature>> table)
    {
      sb.Append(",\"").Append(key).Append("\":{");
      var first = true;
      foreach (var pair in table)
      {
        if (!first) sb.Append(',');
        first = false;
        Quote(sb, pair.Key);
        sb.Append(":[");
        var firstSig = true;
        foreach (var s in pair.Value.Values)
        {
          if (!firstSig) sb.Append(',');
          firstSig = false;
          sb.Append("{\"i\":").Append(s.Index).Append(",\"t\":");
          Quote(sb, s.Delegate);
          sb.Append(",\"r\":");
          Quote(sb, s.Returns);
          sb.Append(",\"g\":[");
          for (var g = 0; g < s.Generics.Length; g++)
          {
            if (g > 0) sb.Append(',');
            Quote(sb, s.Generics[g]);
          }
          sb.Append("],\"p\":[");
          for (var p = 0; p < s.Parameters.Length; p++)
          {
            if (p > 0) sb.Append(',');
            sb.Append('[');
            Quote(sb, s.Parameters[p].type);
            sb.Append(',');
            Quote(sb, s.Parameters[p].name);
            sb.Append(']');
          }
          sb.Append("]}");
        }
        sb.Append(']');
      }
      sb.Append('}');
    }

    private static void Quote(StringBuilder sb, string value)
    {
      sb.Append('"');
      foreach (var c in value)
      {
        switch (c)
        {
          case '"': sb.Append("\\\""); break;
          case '\\': sb.Append("\\\\"); break;
          default:
            if (c < ' ') sb.Append("\\u").Append(((int)c).ToString("x4"));
            else sb.Append(c);
            break;
        }
      }
      sb.Append('"');
    }
  }
}
