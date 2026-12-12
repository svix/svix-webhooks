// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"
	"fmt"
)

// When creating an AzureServiceBusAuthOut, use the appropriate config structure based on the Type:
//   - "sas": Use AzureServiceBusSasAuthOut
type AzureServiceBusAuthOut struct {
	Type   AzureServiceBusAuthOutType   `json:"type"`
	Config AzureServiceBusAuthOutConfig `json:"config"`
}

type AzureServiceBusAuthOutType string

const (
	AzureServiceBusAuthOutTypeSas AzureServiceBusAuthOutType = "sas"
)

type AzureServiceBusAuthOutConfig interface {
	isAzureServiceBusAuthOutConfig()
}

func (AzureServiceBusSasAuthOut) isAzureServiceBusAuthOutConfig() {}

func (i *AzureServiceBusAuthOut) UnmarshalJSON(data []byte) error {
	type Alias AzureServiceBusAuthOut
	aux := struct {
		*Alias
		Config json.RawMessage `json:"config"`
	}{Alias: (*Alias)(i)}

	if err := json.Unmarshal(data, &aux); err != nil {
		return err
	}

	var err error
	switch i.Type {
	case "sas":
		var c AzureServiceBusSasAuthOut
		err = json.Unmarshal(aux.Config, &c)
		i.Config = c
	default:
		// should be unreachable
		return fmt.Errorf("unexpected type %s", i.Type)
	}
	return err
}

func (i AzureServiceBusAuthOut) MarshalJSON() ([]byte, error) {
	type Alias AzureServiceBusAuthOut
	return json.Marshal(&struct{ Alias }{Alias: (Alias)(i)})
}

var AzureServiceBusAuthOutTypeFromString = map[string]AzureServiceBusAuthOutType{
	"sas": AzureServiceBusAuthOutTypeSas,
}
