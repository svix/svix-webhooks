// this file is @generated
using System.Runtime.Serialization;
using System.Text;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace Svix.Models
{
    [JsonConverter(typeof(AzureServiceBusAuthOutConverter))]
    public class AzureServiceBusAuthOut
    {
        [JsonIgnore]
        public required AzureServiceBusAuthOutConfig Config { get; set; }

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

            sb.Append("class AzureServiceBusAuthOut {\n");
            sb.Append("  Config: ").Append(Config).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }

    public class AzureServiceBusAuthOutConfig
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

        private AzureServiceBusAuthOutConfig(object value, ConfigType type)
        {
            _value = value;
            _type = type;
        }

        public static AzureServiceBusAuthOutConfig Sas(
            AzureServiceBusSasAuthOut azureServiceBusSasAuthOut
        ) => new(azureServiceBusSasAuthOut, ConfigType.Sas);

        private enum ConfigType
        {
            [EnumMember(Value = "sas")]
            Sas,
        }

        public TResult Match<TResult>(Func<AzureServiceBusSasAuthOut, TResult> onSas)
        {
            return _type switch
            {
                ConfigType.Sas => onSas((AzureServiceBusSasAuthOut)_value),
                // unreachable
                _ => throw new InvalidOperationException("Unknown config type"),
            };
        }

        public void Switch(Action<AzureServiceBusSasAuthOut>? onSas = null)
        {
            switch (_type)
            {
                case ConfigType.Sas:
                    if (onSas != null)
                    {
                        onSas((AzureServiceBusSasAuthOut)_value);
                    }
                    break;
                default:
                    // unreachable
                    throw new InvalidOperationException("Unknown config type");
            }
        }
    }

    internal class AzureServiceBusAuthOutSurrogate
    {
        [JsonProperty("type", Required = Required.Always)]
        public required string Type { get; set; }

        [JsonProperty("config")]
        public JObject? Config { get; set; }
    }

    public class AzureServiceBusAuthOutConverter : JsonConverter
    {
        public override bool CanConvert(Type objectType)
        {
            return objectType == typeof(AzureServiceBusAuthOut);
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
                serializer.Deserialize<AzureServiceBusAuthOutSurrogate>(reader)
                ?? throw new JsonSerializationException(
                    "Failed to deserialize JSON to AzureServiceBusAuthOutSurrogate"
                );
            if (
                !typeMap.TryGetValue(
                    surrogate.Type,
                    out Func<(JObject, string), AzureServiceBusAuthOutConfig>? func
                )
            )
            {
                throw new JsonSerializationException(
                    $"Unexpected type {surrogate.Type} for AzureServiceBusAuthOutConfig.config"
                );
            }

            AzureServiceBusAuthOutConfig config = func((surrogate.Config, surrogate.Type));

            return new AzureServiceBusAuthOut { Config = config };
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
            Func<(JObject, string), AzureServiceBusAuthOutConfig>
        > typeMap = new()
        {
            ["sas"] = c => AzureServiceBusAuthOutConfig.Sas(ToObj<AzureServiceBusSasAuthOut>(c)),
        };
    }
}
