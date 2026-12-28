// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class McpEventsPollOut
    {
        [JsonProperty("id", Required = Required.Always)]
        public required string Id { get; set; }

        [JsonProperty("events", Required = Required.Always)]
        public required List<McpEventOccurrenceOut> Events { get; set; }

        [JsonProperty("cursor", Required = Required.Always)]
        public required string Cursor { get; set; }

        [JsonProperty("truncated", Required = Required.Always)]
        public required bool Truncated { get; set; }

        [JsonProperty("hasMore", Required = Required.Always)]
        public required bool HasMore { get; set; }

        [JsonProperty("nextPollMs", Required = Required.Always)]
        public required ulong NextPollMs { get; set; }

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventsPollOut {\n");
            sb.Append("  Id: ").Append(Id).Append('\n');
            sb.Append("  Events: ").Append(Events).Append('\n');
            sb.Append("  Cursor: ").Append(Cursor).Append('\n');
            sb.Append("  Truncated: ").Append(Truncated).Append('\n');
            sb.Append("  HasMore: ").Append(HasMore).Append('\n');
            sb.Append("  NextPollMs: ").Append(NextPollMs).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
