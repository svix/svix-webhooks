// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"
	"fmt"
)

// When creating an AzureServiceBusAuthIn, use the appropriate config structure based on the Type:
//   - "sas": Use AzureServiceBusSasAuthIn
type AzureServiceBusAuthIn struct {
	Type   AzureServiceBusAuthInType   `json:"type"`
	Config AzureServiceBusAuthInConfig `json:"config"`
}

type AzureServiceBusAuthInType string

const (
	AzureServiceBusAuthInTypeSas AzureServiceBusAuthInType = "sas"
)

type AzureServiceBusAuthInConfig interface {
	isAzureServiceBusAuthInConfig()
}

func (AzureServiceBusSasAuthIn) isAzureServiceBusAuthInConfig() {}

func (i *AzureServiceBusAuthIn) UnmarshalJSON(data []byte) error {
	type Alias AzureServiceBusAuthIn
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
		var c AzureServiceBusSasAuthIn
		err = json.Unmarshal(aux.Config, &c)
		i.Config = c
	default:
		// should be unreachable
		return fmt.Errorf("unexpected type %s", i.Type)
	}
	return err
}

func (i AzureServiceBusAuthIn) MarshalJSON() ([]byte, error) {
	type Alias AzureServiceBusAuthIn
	return json.Marshal(&struct{ Alias }{Alias: (Alias)(i)})
}

var AzureServiceBusAuthInTypeFromString = map[string]AzureServiceBusAuthInType{
	"sas": AzureServiceBusAuthInTypeSas,
}
