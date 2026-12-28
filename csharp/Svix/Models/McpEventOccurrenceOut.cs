// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    /// <summary>
    /// An event, in the format of an MCP Events `EventOccurrence`.
    /// <summary>
    public class McpEventOccurrenceOut
    {
        [JsonProperty("eventId", Required = Required.Always)]
        public required string EventId { get; set; }

        [JsonProperty("name", Required = Required.Always)]
        public required string Name { get; set; }

        [JsonProperty("timestamp", Required = Required.Always)]
        public required DateTime Timestamp { get; set; }

        [JsonProperty("data", Required = Required.Always)]
        public required Object Data { get; set; }

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventOccurrenceOut {\n");
            sb.Append("  EventId: ").Append(EventId).Append('\n');
            sb.Append("  Name: ").Append(Name).Append('\n');
            sb.Append("  Timestamp: ").Append(Timestamp).Append('\n');
            sb.Append("  Data: ").Append(Data).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
