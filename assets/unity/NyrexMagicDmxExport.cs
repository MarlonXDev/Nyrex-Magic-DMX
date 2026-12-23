#if UNITY_EDITOR
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using Unity.Collections;
using UnityEditor;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace NyrexSystems.MagicDmx
{
    public class MagicDmxExport : EditorWindow
    {
        const string LightType = "VRStageLighting_DMX_Static";
        const string DefinitionType = "VRSL_FixtureDefinitions";

        bool lights = true;
        bool world = true;
        bool onlySelected;
        bool inactive;
        string result = "";

        static bool German { get { return Application.systemLanguage == SystemLanguage.German; } }

        static string T(string en, string de)
        {
            return German ? de : en;
        }

        [MenuItem("Nyrex Systems/Magic DMX Export")]
        public static void Open()
        {
            var w = GetWindow<MagicDmxExport>(true, "Magic DMX Export");
            w.minSize = new Vector2(380, 230);
        }

        void OnGUI()
        {
            GUILayout.Space(8);
            EditorGUILayout.LabelField(T("Scene", "Szene"), SceneManager.GetActiveScene().name);
            lights = EditorGUILayout.ToggleLeft(T("VRSL lights with DMX address and position", "VRSL-Lampen mit DMX-Adresse und Position"), lights);
            world = EditorGUILayout.ToggleLeft(T("World model for the 3D stage", "Weltmodell für die 3D-Bühne"), world);
            using (new EditorGUI.DisabledScope(!world))
            {
                EditorGUI.indentLevel++;
                onlySelected = EditorGUILayout.ToggleLeft(T("Only selected objects", "Nur markierte Objekte"), onlySelected);
                inactive = EditorGUILayout.ToggleLeft(T("Include disabled objects", "Ausgeschaltete Objekte mitnehmen"), inactive);
                EditorGUI.indentLevel--;
            }
            GUILayout.Space(8);
            using (new EditorGUI.DisabledScope(!lights && !world))
            {
                if (GUILayout.Button(T("Export…", "Exportieren…"), GUILayout.Height(28)))
                {
                    Export();
                }
            }
            GUILayout.Space(6);
            if (result.Length > 0)
            {
                EditorGUILayout.HelpBox(result, MessageType.Info);
            }
        }

        void Export()
        {
            string scene = SceneManager.GetActiveScene().name;
            string path = EditorUtility.SaveFilePanel("Magic DMX Export", "", string.IsNullOrEmpty(scene) ? "Stage" : scene, "nmdxunity");
            if (string.IsNullOrEmpty(path))
            {
                return;
            }
            try
            {
                List<MonoBehaviour> found = FindLights();
                var skip = new HashSet<Renderer>();
                foreach (MonoBehaviour l in found)
                {
                    foreach (Renderer r in l.GetComponentsInChildren<Renderer>(true))
                    {
                        skip.Add(r);
                    }
                }
                string model = "";
                long triangles = 0;
                if (world)
                {
                    model = Path.GetFileNameWithoutExtension(path) + ".glb";
                    triangles = new GlbWriter().Write(Path.Combine(Path.GetDirectoryName(path), model), Renderers(skip));
                    if (triangles == 0)
                    {
                        model = "";
                    }
                }
                File.WriteAllText(path, Json(scene, model, lights ? found : new List<MonoBehaviour>()), new UTF8Encoding(false));
                result = T("Done: ", "Fertig: ") + (lights ? found.Count : 0) + T(" lights, ", " Lampen, ") + triangles.ToString("N0") + T(" triangles.", " Dreiecke.");
                EditorUtility.RevealInFinder(path);
            }
            catch (Exception e)
            {
                result = e.Message;
                Debug.LogException(e);
            }
            finally
            {
                EditorUtility.ClearProgressBar();
            }
        }

        static bool InScene(Component c)
        {
            return c != null && c.gameObject.scene.IsValid() && c.gameObject.scene.isLoaded && !EditorUtility.IsPersistent(c);
        }

        List<MonoBehaviour> FindLights()
        {
            var list = new List<MonoBehaviour>();
            foreach (MonoBehaviour m in Resources.FindObjectsOfTypeAll<MonoBehaviour>())
            {
                if (InScene(m) && m.GetType().Name == LightType && (inactive || m.gameObject.activeInHierarchy))
                {
                    list.Add(m);
                }
            }
            list.Sort((a, b) => EditorUtility.NaturalCompare(a.gameObject.name, b.gameObject.name));
            return list;
        }

        List<Renderer> Renderers(HashSet<Renderer> skip)
        {
            var list = new List<Renderer>();
            var roots = new HashSet<Transform>(Selection.transforms);
            foreach (Renderer r in Resources.FindObjectsOfTypeAll<Renderer>())
            {
                if (!InScene(r) || skip.Contains(r) || !(r is MeshRenderer || r is SkinnedMeshRenderer))
                {
                    continue;
                }
                if (!inactive && (!r.enabled || !r.gameObject.activeInHierarchy))
                {
                    continue;
                }
                if (onlySelected)
                {
                    bool inside = false;
                    for (Transform t = r.transform; t != null && !inside; t = t.parent)
                    {
                        inside = roots.Contains(t);
                    }
                    if (!inside)
                    {
                        continue;
                    }
                }
                LODGroup lod = r.GetComponentInParent<LODGroup>();
                if (lod != null)
                {
                    LOD[] levels = lod.GetLODs();
                    bool lower = false;
                    for (int i = 1; i < levels.Length && !lower; i++)
                    {
                        lower = Array.IndexOf(levels[i].renderers, r) >= 0;
                    }
                    if (lower && Array.IndexOf(levels[0].renderers, r) < 0)
                    {
                        continue;
                    }
                }
                list.Add(r);
            }
            return list;
        }

        static string Quote(string s)
        {
            var b = new StringBuilder("\"");
            foreach (char c in s ?? "")
            {
                if (c == '"' || c == '\\')
                {
                    b.Append('\\').Append(c);
                }
                else if (c < ' ')
                {
                    b.Append("\\u").Append(((int)c).ToString("x4"));
                }
                else
                {
                    b.Append(c);
                }
            }
            return b.Append('"').ToString();
        }

        internal static string Num(float v)
        {
            return (float.IsNaN(v) || float.IsInfinity(v) ? 0f : v).ToString("R", CultureInfo.InvariantCulture);
        }

        static string Bool(bool b)
        {
            return b ? "true" : "false";
        }

        static int Int(SerializedObject o, string name, int fallback)
        {
            SerializedProperty p = o.FindProperty(name);
            return p != null && p.propertyType == SerializedPropertyType.Integer ? p.intValue : fallback;
        }

        static float Float(SerializedObject o, string name, float fallback)
        {
            SerializedProperty p = o.FindProperty(name);
            return p != null && p.propertyType == SerializedPropertyType.Float ? p.floatValue : fallback;
        }

        static bool Flag(SerializedObject o, string name)
        {
            SerializedProperty p = o.FindProperty(name);
            return p != null && p.propertyType == SerializedPropertyType.Boolean && p.boolValue;
        }

        static SerializedProperty Definitions()
        {
            foreach (string guid in AssetDatabase.FindAssets("t:" + DefinitionType))
            {
                var asset = AssetDatabase.LoadAssetAtPath<ScriptableObject>(AssetDatabase.GUIDToAssetPath(guid));
                if (asset != null)
                {
                    SerializedProperty p = new SerializedObject(asset).FindProperty("definitions");
                    if (p != null && p.isArray && p.arraySize > 0)
                    {
                        return p;
                    }
                }
            }
            return null;
        }

        static string Json(string scene, string model, List<MonoBehaviour> list)
        {
            SerializedProperty definitions = list.Count > 0 ? Definitions() : null;
            var b = new StringBuilder();
            b.Append("{\"format\":\"nyrex-unity-stage\",\"version\":1,\"scene\":").Append(Quote(scene));
            b.Append(",\"model\":").Append(Quote(model)).Append(",\"lights\":[");
            for (int i = 0; i < list.Count; i++)
            {
                MonoBehaviour m = list[i];
                var o = new SerializedObject(m);
                string prefab = m.gameObject.name;
                GameObject source = PrefabUtility.GetCorrespondingObjectFromOriginalSource(m.gameObject);
                if (source != null)
                {
                    prefab = source.name;
                }
                bool sector = Flag(o, "useLegacySectorMode");
                int channel = Int(o, "dmxChannel", 1);
                int universe = Int(o, "dmxUniverse", 1);
                bool single = Flag(o, "singleChannelMode");
                if (sector)
                {
                    int linear = Math.Abs(Int(o, "sector", 0) * 13) + (single ? Math.Abs(Int(o, "Channel", 0)) : 0);
                    universe = linear / 520 + 1;
                    channel = linear % 520 + 1;
                }
                string kind = "";
                var names = new List<string>();
                int def = Int(o, "fixtureDefintion", -1);
                if (definitions != null && def >= 0 && def < definitions.arraySize)
                {
                    SerializedProperty d = definitions.GetArrayElementAtIndex(def);
                    SerializedProperty n = d.FindPropertyRelative("name");
                    SerializedProperty c = d.FindPropertyRelative("channelNames");
                    kind = n != null ? n.stringValue : "";
                    for (int k = 0; c != null && k < c.arraySize; k++)
                    {
                        names.Add(c.GetArrayElementAtIndex(k).stringValue);
                    }
                }
                Match size = Regex.Match(prefab, "(\\d+)CH", RegexOptions.IgnoreCase);
                int count = single ? 1 : size.Success ? int.Parse(size.Groups[1].Value) : 0;
                Transform t = m.transform;
                Vector3 p = t.position;
                Quaternion q = t.rotation;
                if (i > 0)
                {
                    b.Append(',');
                }
                b.Append("\n{\"name\":").Append(Quote(m.gameObject.name)).Append(",\"prefab\":").Append(Quote(prefab));
                b.Append(",\"kind\":").Append(Quote(kind)).Append(",\"size\":").Append(count).Append(",\"channels\":[");
                for (int k = 0; k < names.Count; k++)
                {
                    b.Append(k > 0 ? "," : "").Append(Quote(names[k]));
                }
                b.Append("],\"channel\":").Append(channel).Append(",\"universe\":").Append(universe);
                b.Append(",\"pos\":[").Append(Num(p.x)).Append(',').Append(Num(p.y)).Append(',').Append(Num(p.z)).Append(']');
                b.Append(",\"rot\":[").Append(Num(q.x)).Append(',').Append(Num(q.y)).Append(',').Append(Num(q.z)).Append(',').Append(Num(q.w)).Append(']');
                b.Append(",\"pan\":").Append(Num(Float(o, "maxMinPan", 180f))).Append(",\"tilt\":").Append(Num(Float(o, "maxMinTilt", -180f)));
                b.Append(",\"panOffset\":").Append(Num(Float(o, "panOffsetBlueGreen", 0f))).Append(",\"tiltOffset\":").Append(Num(Float(o, "tiltOffsetBlue", 90f)));
                b.Append(",\"invertPan\":").Append(Bool(Flag(o, "invertPan"))).Append(",\"invertTilt\":").Append(Bool(Flag(o, "invertTilt")));
                b.Append(",\"cone\":").Append(Num(Float(o, "coneWidth", 2.5f))).Append('}');
            }
            return b.Append("\n]}\n").ToString();
        }
    }

    class GlbWriter
    {
        class Part
        {
            public Color color;
            public MemoryStream positions = new MemoryStream();
            public MemoryStream indices = new MemoryStream();
            public int vertices;
            public int count;
            public Vector3 min = Vector3.one * float.MaxValue;
            public Vector3 max = Vector3.one * float.MinValue;
        }

        readonly Dictionary<Color32, Part> parts = new Dictionary<Color32, Part>();
        readonly Dictionary<Texture, Color> averages = new Dictionary<Texture, Color>();

        public long Write(string path, List<Renderer> renderers)
        {
            for (int i = 0; i < renderers.Count; i++)
            {
                if (i % 20 == 0)
                {
                    EditorUtility.DisplayProgressBar("Magic DMX Export", renderers[i].name, i / (float)renderers.Count);
                }
                Add(renderers[i]);
            }
            long triangles = 0;
            foreach (Part p in parts.Values)
            {
                triangles += p.count / 3;
            }
            if (triangles > 0)
            {
                Save(path);
            }
            return triangles;
        }

        void Add(Renderer r)
        {
            Mesh mesh;
            Matrix4x4 m = r.transform.localToWorldMatrix;
            Mesh baked = null;
            var skinned = r as SkinnedMeshRenderer;
            if (skinned != null)
            {
                if (skinned.sharedMesh == null)
                {
                    return;
                }
                baked = new Mesh();
                skinned.BakeMesh(baked);
                mesh = baked;
                m = Matrix4x4.TRS(r.transform.position, r.transform.rotation, Vector3.one);
            }
            else
            {
                var filter = r.GetComponent<MeshFilter>();
                mesh = filter != null ? filter.sharedMesh : null;
            }
            if (mesh != null && mesh.vertexCount > 0)
            {
                using (Mesh.MeshDataArray data = MeshUtility.AcquireReadOnlyMeshData(mesh))
                {
                    AddMesh(data[0], m, r.sharedMaterials);
                }
            }
            if (baked != null)
            {
                UnityEngine.Object.DestroyImmediate(baked);
            }
        }

        void AddMesh(Mesh.MeshData data, Matrix4x4 m, Material[] materials)
        {
            using (var source = new NativeArray<Vector3>(data.vertexCount, Allocator.Temp))
            {
                data.GetVertices(source);
                bool flipped = m.determinant < 0f;
                for (int s = 0; s < data.subMeshCount; s++)
                {
                    var sub = data.GetSubMesh(s);
                    if (sub.topology != MeshTopology.Triangles || sub.indexCount < 3)
                    {
                        continue;
                    }
                    Material mat = materials.Length > 0 ? materials[Mathf.Min(s, materials.Length - 1)] : null;
                    Part part = PartFor(mat);
                    using (var idx = new NativeArray<int>(sub.indexCount, Allocator.Temp))
                    {
                        data.GetIndices(idx, s);
                        var map = new Dictionary<int, int>();
                        var pos = new BinaryWriter(part.positions);
                        var ind = new BinaryWriter(part.indices);
                        for (int i = 0; i + 2 < idx.Length; i += 3)
                        {
                            int a = Vertex(idx[i], source, m, map, part, pos);
                            int b = Vertex(idx[i + 1], source, m, map, part, pos);
                            int c = Vertex(idx[i + 2], source, m, map, part, pos);
                            ind.Write((uint)a);
                            ind.Write((uint)(flipped ? b : c));
                            ind.Write((uint)(flipped ? c : b));
                            part.count += 3;
                        }
                        pos.Flush();
                        ind.Flush();
                    }
                }
            }
        }

        static int Vertex(int i, NativeArray<Vector3> source, Matrix4x4 m, Dictionary<int, int> map, Part part, BinaryWriter w)
        {
            int n;
            if (map.TryGetValue(i, out n))
            {
                return n;
            }
            Vector3 v = m.MultiplyPoint3x4(source[i]);
            v.x = -v.x;
            w.Write(v.x);
            w.Write(v.y);
            w.Write(v.z);
            part.min = Vector3.Min(part.min, v);
            part.max = Vector3.Max(part.max, v);
            n = part.vertices++;
            map[i] = n;
            return n;
        }

        Part PartFor(Material mat)
        {
            Color c = new Color(0.6f, 0.6f, 0.6f);
            if (mat != null)
            {
                c = mat.HasProperty("_BaseColor") ? mat.GetColor("_BaseColor") : mat.HasProperty("_Color") ? mat.GetColor("_Color") : Color.white;
                Texture tex = mat.HasProperty("_MainTex") ? mat.GetTexture("_MainTex") : null;
                if (tex == null && mat.HasProperty("_BaseMap"))
                {
                    tex = mat.GetTexture("_BaseMap");
                }
                if (tex != null)
                {
                    c *= Average(tex);
                }
            }
            c.a = 1f;
            Color32 key = c;
            key = new Color32((byte)(key.r & 0xF8), (byte)(key.g & 0xF8), (byte)(key.b & 0xF8), 255);
            Part p;
            if (!parts.TryGetValue(key, out p))
            {
                p = new Part { color = ((Color)key).linear };
                parts[key] = p;
            }
            return p;
        }

        Color Average(Texture tex)
        {
            Color c;
            if (averages.TryGetValue(tex, out c))
            {
                return c;
            }
            c = Color.white;
            if (tex.dimension == UnityEngine.Rendering.TextureDimension.Tex2D)
            {
                RenderTexture rt = RenderTexture.GetTemporary(16, 16, 0, RenderTextureFormat.ARGB32, RenderTextureReadWrite.sRGB);
                RenderTexture old = RenderTexture.active;
                Graphics.Blit(tex, rt);
                RenderTexture.active = rt;
                var small = new Texture2D(16, 16, TextureFormat.RGBA32, false);
                small.ReadPixels(new Rect(0, 0, 16, 16), 0, 0);
                RenderTexture.active = old;
                RenderTexture.ReleaseTemporary(rt);
                Color sum = Color.clear;
                Color[] px = small.GetPixels();
                foreach (Color p in px)
                {
                    sum += p;
                }
                c = sum / px.Length;
                UnityEngine.Object.DestroyImmediate(small);
            }
            averages[tex] = c;
            return c;
        }

        void Save(string path)
        {
            var views = new StringBuilder();
            var accessors = new StringBuilder();
            var materials = new StringBuilder();
            var primitives = new StringBuilder();
            long offset = 0;
            int n = 0;
            var used = new List<Part>();
            foreach (Part p in parts.Values)
            {
                if (p.count == 0)
                {
                    continue;
                }
                string comma = n > 0 ? "," : "";
                long len = p.positions.Length;
                views.Append(comma).Append("{\"buffer\":0,\"byteOffset\":").Append(offset).Append(",\"byteLength\":").Append(len).Append(",\"target\":34962}");
                views.Append(",{\"buffer\":0,\"byteOffset\":").Append(offset + len).Append(",\"byteLength\":").Append(p.indices.Length).Append(",\"target\":34963}");
                accessors.Append(comma).Append("{\"bufferView\":").Append(n * 2).Append(",\"componentType\":5126,\"type\":\"VEC3\",\"count\":").Append(p.vertices);
                accessors.Append(",\"min\":[").Append(Vec(p.min)).Append("],\"max\":[").Append(Vec(p.max)).Append("]}");
                accessors.Append(",{\"bufferView\":").Append(n * 2 + 1).Append(",\"componentType\":5125,\"type\":\"SCALAR\",\"count\":").Append(p.count).Append('}');
                materials.Append(comma).Append("{\"pbrMetallicRoughness\":{\"baseColorFactor\":[").Append(Vec(new Vector3(p.color.r, p.color.g, p.color.b))).Append(",1]}}");
                primitives.Append(comma).Append("{\"attributes\":{\"POSITION\":").Append(n * 2).Append("},\"indices\":").Append(n * 2 + 1).Append(",\"material\":").Append(n).Append('}');
                offset += len + p.indices.Length;
                used.Add(p);
                n++;
            }
            string json = "{\"asset\":{\"version\":\"2.0\",\"generator\":\"Nyrex Magic DMX\"},\"scene\":0,\"scenes\":[{\"nodes\":[0]}],\"nodes\":[{\"mesh\":0}],\"meshes\":[{\"primitives\":["
                + primitives + "]}],\"materials\":[" + materials + "],\"accessors\":[" + accessors + "],\"bufferViews\":[" + views
                + "],\"buffers\":[{\"byteLength\":" + offset + "}]}";
            byte[] head = Encoding.UTF8.GetBytes(json);
            int pad = (4 - head.Length % 4) % 4;
            long total = 12 + 8 + head.Length + pad + 8 + offset;
            if (total > uint.MaxValue)
            {
                throw new InvalidOperationException("The world is too large for one file. Export only selected objects.");
            }
            using (var file = new BinaryWriter(File.Create(path)))
            {
                file.Write(0x46546C67u);
                file.Write(2u);
                file.Write((uint)total);
                file.Write((uint)(head.Length + pad));
                file.Write(0x4E4F534Au);
                file.Write(head);
                for (int i = 0; i < pad; i++)
                {
                    file.Write((byte)' ');
                }
                file.Write((uint)offset);
                file.Write(0x004E4942u);
                file.Flush();
                foreach (Part p in used)
                {
                    p.positions.WriteTo(file.BaseStream);
                    p.indices.WriteTo(file.BaseStream);
                }
            }
        }

        static string Vec(Vector3 v)
        {
            return MagicDmxExport.Num(v.x) + "," + MagicDmxExport.Num(v.y) + "," + MagicDmxExport.Num(v.z);
        }
    }
}
#endif
