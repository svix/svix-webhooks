// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class ApiKeyPatch
    {
        [JsonProperty("name")]
        public MaybeUnset<string?> Name { get; set; } = MaybeUnset<string?>.Unset();

        public bool ShouldSerializeName() => !Name.IsUnset;

        [JsonProperty("scopes")]
        public MaybeUnset<List<string>?> Scopes { get; set; } = MaybeUnset<List<string>?>.Unset();

        public bool ShouldSerializeScopes() => !Scopes.IsUnset;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class ApiKeyPatch {\n");
            sb.Append("  Name: ").Append(Name).Append('\n');
            sb.Append("  Scopes: ").Append(Scopes).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
