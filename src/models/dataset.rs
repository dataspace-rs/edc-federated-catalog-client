use edc_connector_client::types::policy::Policy;
use serde::{Deserialize, Serialize};
use serde_with::{OneOrMany, formats::PreferMany, serde_as};

#[serde_as]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dataset {
  #[serde(rename = "@id")]
  pub id: String,
  #[serde(rename = "@type")]
  pub r#type: String,
  #[serde(rename = "http://www.w3.org/ns/odrl/2/hasPolicy")]
  #[serde_as(deserialize_as = "OneOrMany<_, PreferMany>")]
  pub has_policy: Vec<Policy>,
  #[serde(rename = "name", alias = "edc:name")]
  pub name: String,
  #[serde(rename = "contenttype", alias = "edc:contenttype")]
  pub content_type: String,
  #[serde(alias = "http://purl.org/dc/terms/title", default)]
  pub title: Option<String>,
  #[serde(alias = "http://www.w3.org/2000/01/rdf-schema#comment", default)]
  pub description: Option<String>,
  #[serde(alias = "http://www.w3.org/ns/dcat#version", default)]
  pub version: Option<String>,
  #[serde(alias = "http://purl.org/dc/terms/creator", default)]
  pub creator: Option<Creator>,
  #[serde(alias = "http://xmlns.com/foaf/0.1/thumbnail", default)]
  pub thumbnail: Option<Thumbnail>,
  #[serde(alias = "http://www.w3.org/ns/dcat#keyword", default)]
  #[serde_as(deserialize_as = "OneOrMany<_, PreferMany>")]
  pub keywords: Vec<String>,
  #[serde(alias = "http://www.w3.org/ns/dcat#landingPage", default)]
  pub landing_page: Option<String>,
  #[serde(
    rename = "type",
    alias = "dct:type",
    alias = "http://purl.org/dc/terms/type",
    default
  )]
  #[serde_as(deserialize_as = "OneOrMany<_, PreferMany>")]
  pub dcterm_types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thumbnail {
  #[serde(alias = "rdf:resource")]
  pub resource: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Creator {
  #[serde(alias = "http://xmlns.com/foaf/0.1/name")]
  pub name: String,
  #[serde(alias = "http://xmlns.com/foaf/0.1/thumbnail")]
  pub thumbnail: Option<Thumbnail>,
}
