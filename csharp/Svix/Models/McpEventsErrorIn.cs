// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    /// <summary>
    /// A JSON-RPC error, as sent in MCP Events' `terminated` envelope.
    /// <summary>
    public class McpEventsErrorIn
    {
        [JsonProperty("code", Required = Required.Always)]
        public required long Code { get; set; }

        [JsonProperty("message", Required = Required.Always)]
        public required string Message { get; set; }

        [JsonProperty("data")]
        public Object? Data { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventsErrorIn {\n");
            sb.Append("  Code: ").Append(Code).Append('\n');
            sb.Append("  Message: ").Append(Message).Append('\n');
            sb.Append("  Data: ").Append(Data).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
