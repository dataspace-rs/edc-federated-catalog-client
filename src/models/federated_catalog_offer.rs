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
  #[serde(rename = "http://www.w3.org/ns/dcat#dataset")]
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

  #[serde(alias = "http://purl.org/dc/terms/title", default)]
  pub title: Option<String>,
  #[serde(alias = "http://www.w3.org/2000/01/rdf-schema#comment", default)]
  pub description: Option<String>,
  #[serde(alias = "http://www.w3.org/ns/dcat#version", default)]
  pub version: Option<String>,
  #[serde(alias = "http://purl.org/dc/terms/creator", default)]
  pub creator: Option<FederatedCatalogCreator>,
  #[serde(alias = "http://xmlns.com/foaf/0.1/thumbnail", default)]
  pub thumbnail: Option<FederatedCatalogThumbnail>,
  #[serde(alias = "http://www.w3.org/ns/dcat#keyword", default)]
  pub keywords: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FederatedCatalogThumbnail {
  #[serde(alias = "rdf:resource")]
  pub resource: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FederatedCatalogCreator {
  #[serde(alias = "http://xmlns.com/foaf/0.1/name")]
  pub name: String,
  #[serde(alias = "http://xmlns.com/foaf/0.1/thumbnail")]
  pub thumbnail: FederatedCatalogThumbnail,
}
