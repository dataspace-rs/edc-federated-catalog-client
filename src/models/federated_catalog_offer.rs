use super::{Dataset, ParticipantId, Service};
use serde::{Deserialize, Serialize};
use serde_with::{OneOrMany, formats::PreferMany, serde_as};

#[serde_as]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FederatedCatalogOffer {
  #[serde(rename = "@id")]
  pub id: String,
  #[serde(rename = "@type")]
  pub r#type: String,
  #[serde(
    rename = "http://www.w3.org/ns/dcat#dataset",
    default,
    skip_serializing_if = "Vec::is_empty"
  )]
  #[serde_as(deserialize_as = "OneOrMany<_, PreferMany>")]
  pub dataset: Vec<Dataset>,
  #[serde(rename = "http://www.w3.org/ns/dcat#service")]
  pub service: Service,
  #[serde(
    rename = "participantId",
    alias = "dspace:participantId",
    alias = "https://w3id.org/dspace/2025/1/participantId"
  )]
  pub participant_id: ParticipantId,
  #[serde(alias = "edc:originator")]
  pub originator: String,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse_federated_catalog_offer() {
    let source_without_dataset = serde_json::json!( {
      "@id": "123456",
      "@type": "Catalog",
      "http://www.w3.org/ns/dcat#service": {
        "@id": "123456",
        "@type": "ConnectorOffer",
        "http://www.w3.org/ns/dcat#endpointDescription": "This is a service",
        "http://www.w3.org/ns/dcat#endpointURL": "https://example.com/connector",
      },
      "https://w3id.org/dspace/2025/1/participantId": {
        "@id": "123456",
      },
      "edc:originator": "123456"
    });

    let offer = serde_json::from_value::<FederatedCatalogOffer>(source_without_dataset);

    if offer.is_err() {
      println!("{:?}", offer);
    }

    assert!(offer.is_ok());

    let source_empty_dataset = serde_json::json!( {
      "@id": "123456",
      "@type": "Catalog",
      "http://www.w3.org/ns/dcat#dataset": [],
      "http://www.w3.org/ns/dcat#service": {
        "@id": "123456",
        "@type": "ConnectorOffer",
        "http://www.w3.org/ns/dcat#endpointDescription": "This is a service",
        "http://www.w3.org/ns/dcat#endpointURL": "https://example.com/connector",
      },
      "https://w3id.org/dspace/2025/1/participantId": {
        "@id": "123456",
      },
      "edc:originator": "123456"
    });

    let offer = serde_json::from_value::<FederatedCatalogOffer>(source_empty_dataset);

    if offer.is_err() {
      println!("{:?}", offer);
    }

    assert!(offer.is_ok());
  }
}
