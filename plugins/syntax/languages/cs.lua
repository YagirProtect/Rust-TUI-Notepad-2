return {
    id = "cs",
    name = "C#",
    extension = "cs",
    keywords = "abstract as async await base break case catch checked class const continue default delegate do else enum event explicit extern false finally fixed for foreach goto if implicit in interface internal is lock namespace new null operator out override params partial private protected public readonly record ref required return sealed sizeof stackalloc static struct switch this throw true try typeof unchecked unsafe using var virtual void volatile when where while with yield",
    types = "bool byte sbyte char decimal double float int uint long ulong object short ushort string dynamic nint nuint",
    directives = "region endregion if elif else endif end ifelse define undef error warning line pragma nullable",
    directive_kinds = { region = "region", endregion = "region" },
    classes = "Action Func Predicate Comparison EventHandler Exception ArgumentException InvalidOperationException Task ValueTask List Dictionary HashSet Queue Stack LinkedList Tuple ValueTuple StringBuilder CancellationToken CancellationTokenSource Object String Array Type MonoBehaviour Behaviour Component GameObject Transform RectTransform ScriptableObject Coroutine WaitForSeconds WaitForSecondsRealtime WaitUntil WaitWhile WaitForEndOfFrame WaitForFixedUpdate AsyncOperation Camera Light Rigidbody Rigidbody2D Collider Collider2D BoxCollider BoxCollider2D SphereCollider CapsuleCollider CharacterController Collision Collision2D Mesh MeshFilter MeshRenderer SkinnedMeshRenderer Sprite SpriteRenderer Material Shader Texture Texture2D RenderTexture AudioSource AudioClip AudioListener Animator Animation AnimationClip AnimatorController Canvas CanvasGroup CanvasRenderer Font Resources Debug Time Input Application Physics Physics2D Random Mathf Vector2 Vector3 Vector4 Vector2Int Vector3Int Quaternion Color Color32 Rect Bounds LayerMask Ray RaycastHit RaycastHit2D Scene SceneManager UnityEvent UnityAction Button Toggle Text Image RawImage Slider Scrollbar ScrollRect Dropdown TMP_Text TextMeshPro TextMeshProUGUI",
    -- C# convention: I followed by an uppercase letter. Known types above take precedence.
    classify_identifier = function(word)
        if word:match("^I[A-Z]") then
            return "interface"
        end
    end,
    line_comments = { "//" },
    block_comments = { { "/*", "*/" } },
    quotes = { ['"'] = true, ["'"] = true },
    verbatim_strings = true,
}
