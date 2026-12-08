// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class McpEventsUnsubscribeOut
    {
        [JsonProperty("terminatedDelivered")]
        public bool? TerminatedDelivered { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class McpEventsUnsubscribeOut {\n");
            sb.Append("  TerminatedDelivered: ").Append(TerminatedDelivered).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
