// this file is @generated
using System.Runtime.Serialization;
using System.Text;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace Svix.Models
{
    [JsonConverter(typeof(AzureServiceBusAuthInConverter))]
    public class AzureServiceBusAuthIn
    {
        [JsonIgnore]
        public required AzureServiceBusAuthInConfig Config { get; set; }

        [JsonProperty("type")]
        private string Type => Config.GetDiscriminator();

        [JsonProperty("config")]
        private object realConfig
        {
            get => Config.GetContent();
            set => Config.SetContent(value);
        }

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class AzureServiceBusAuthIn {\n");
            sb.Append("  Config: ").Append(Config).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }

    public class AzureServiceBusAuthInConfig
    {
        private object _value;
        private readonly ConfigType _type;

        internal string GetDiscriminator()
        {
            var memberInfo = typeof(ConfigType).GetMember(_type.ToString());
            var enumMember = memberInfo[0]
                .GetCustomAttributes(false)
                .OfType<EnumMemberAttribute>()
                .FirstOrDefault();
            return enumMember?.Value ?? _type.ToString().ToLower();
        }

        internal void SetContent(object value)
        {
            _value = value;
        }

        public object GetContent()
        {
            return _value;
        }

        private AzureServiceBusAuthInConfig(object value, ConfigType type)
        {
            _value = value;
            _type = type;
        }

        public static AzureServiceBusAuthInConfig Sas(
            AzureServiceBusSasAuthIn azureServiceBusSasAuthIn
        ) => new(azureServiceBusSasAuthIn, ConfigType.Sas);

        private enum ConfigType
        {
            [EnumMember(Value = "sas")]
            Sas,
        }

        public TResult Match<TResult>(Func<AzureServiceBusSasAuthIn, TResult> onSas)
        {
            return _type switch
            {
                ConfigType.Sas => onSas((AzureServiceBusSasAuthIn)_value),
                // unreachable
                _ => throw new InvalidOperationException("Unknown config type"),
            };
        }

        public void Switch(Action<AzureServiceBusSasAuthIn>? onSas = null)
        {
            switch (_type)
            {
                case ConfigType.Sas:
                    if (onSas != null)
                    {
                        onSas((AzureServiceBusSasAuthIn)_value);
                    }
                    break;
                default:
                    // unreachable
                    throw new InvalidOperationException("Unknown config type");
            }
        }
    }

    internal class AzureServiceBusAuthInSurrogate
    {
        [JsonProperty("type", Required = Required.Always)]
        public required string Type { get; set; }

        [JsonProperty("config")]
        public JObject? Config { get; set; }
    }

    public class AzureServiceBusAuthInConverter : JsonConverter
    {
        public override bool CanConvert(Type objectType)
        {
            return objectType == typeof(AzureServiceBusAuthIn);
        }

        public override bool CanWrite
        {
            get { return false; }
        }

        public override void WriteJson(JsonWriter writer, object? value, JsonSerializer serializer)
        {
            // unreachable: CanWrite tells Newtonsoft not to call this method
            throw new NotImplementedException();
        }

        public override object ReadJson(
            JsonReader reader,
            Type objectType,
            object? existingValue,
            JsonSerializer serializer
        )
        {
            var surrogate =
                serializer.Deserialize<AzureServiceBusAuthInSurrogate>(reader)
                ?? throw new JsonSerializationException(
                    "Failed to deserialize JSON to AzureServiceBusAuthInSurrogate"
                );
            if (
                !typeMap.TryGetValue(
                    surrogate.Type,
                    out Func<(JObject, string), AzureServiceBusAuthInConfig>? func
                )
            )
            {
                throw new JsonSerializationException(
                    $"Unexpected type {surrogate.Type} for AzureServiceBusAuthInConfig.config"
                );
            }

            AzureServiceBusAuthInConfig config = func((surrogate.Config, surrogate.Type));

            return new AzureServiceBusAuthIn { Config = config };
        }

        private static T ToObj<T>((JObject, string) args)
        {
            var loadedObj =
                args.Item1.ToObject<T>()
                ?? throw new JsonSerializationException(
                    $"Failed to deserialize {args.Item2} config"
                );
            return loadedObj;
        }

        private readonly Dictionary<
            string,
            Func<(JObject, string), AzureServiceBusAuthInConfig>
        > typeMap = new()
        {
            ["sas"] = c => AzureServiceBusAuthInConfig.Sas(ToObj<AzureServiceBusSasAuthIn>(c)),
        };
    }
}
