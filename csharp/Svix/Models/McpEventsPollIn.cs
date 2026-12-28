// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class McpEventsPollIn
    {
        [JsonProperty("name", Required = Required.Always)]
        public required string Name { get; set; }

        [JsonProperty("arguments")]
        public Object? Arguments { get; set; } = null;

        [JsonProperty("cursor")]
        public string? Cursor { get; set; } = null;

        [JsonProperty("maxAgeMs")]
        public ulong? MaxAgeMs { get; set; } = null;

        [JsonProperty("maxEvents")]
        public ushort? MaxEvents { get; set; } = null;

        [JsonProperty("subscriber")]
        public string? Subscriber { get; set; } = null;

        [JsonProperty("ttlMs")]
        public ulong? TtlMs { get; set; } = null;

        [JsonProperty("channels")]
        public List<string>? Channels { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventsPollIn {\n");
            sb.Append("  Name: ").Append(Name).Append('\n');
            sb.Append("  Arguments: ").Append(Arguments).Append('\n');
            sb.Append("  Cursor: ").Append(Cursor).Append('\n');
            sb.Append("  MaxAgeMs: ").Append(MaxAgeMs).Append('\n');
            sb.Append("  MaxEvents: ").Append(MaxEvents).Append('\n');
            sb.Append("  Subscriber: ").Append(Subscriber).Append('\n');
            sb.Append("  TtlMs: ").Append(TtlMs).Append('\n');
            sb.Append("  Channels: ").Append(Channels).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
