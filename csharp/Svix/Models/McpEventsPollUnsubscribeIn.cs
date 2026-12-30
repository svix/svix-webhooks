// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class McpEventsPollUnsubscribeIn
    {
        [JsonProperty("name", Required = Required.Always)]
        public required string Name { get; set; }

        [JsonProperty("arguments")]
        public Object? Arguments { get; set; } = null;

        [JsonProperty("subscriber")]
        public string? Subscriber { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventsPollUnsubscribeIn {\n");
            sb.Append("  Name: ").Append(Name).Append('\n');
            sb.Append("  Arguments: ").Append(Arguments).Append('\n');
            sb.Append("  Subscriber: ").Append(Subscriber).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
