// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class ExportEventTypeJsonOut
    {
        [JsonProperty("openapiSchema", Required = Required.Always)]
        public required Object OpenapiSchema { get; set; }

        [JsonProperty("truncated", Required = Required.Always)]
        public required bool Truncated { get; set; }

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class ExportEventTypeJsonOut {\n");
            sb.Append("  OpenapiSchema: ").Append(OpenapiSchema).Append('\n');
            sb.Append("  Truncated: ").Append(Truncated).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
