use anyhow::{Context, Result};
use lopdf::Document;
use std::collections::HashMap;
use std::path::Path;

pub struct PdfMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub modification_date: Option<String>,
    pub keywords: Option<String>,
    pub page_count: u32,
    pub pdf_version: String,
}

impl PdfMetadata {
    pub fn to_hashmap(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();

        if let Some(ref title) = self.title {
            map.insert("Title".to_string(), title.clone());
        }
        if let Some(ref author) = self.author {
            map.insert("Author".to_string(), author.clone());
        }
        if let Some(ref subject) = self.subject {
            map.insert("Subject".to_string(), subject.clone());
        }
        if let Some(ref creator) = self.creator {
            map.insert("Creator".to_string(), creator.clone());
        }
        if let Some(ref producer) = self.producer {
            map.insert("Producer".to_string(), producer.clone());
        }
        if let Some(ref creation_date) = self.creation_date {
            map.insert("CreationDate".to_string(), creation_date.clone());
        }
        if let Some(ref mod_date) = self.modification_date {
            map.insert("ModificationDate".to_string(), mod_date.clone());
        }
        if let Some(ref keywords) = self.keywords {
            map.insert("Keywords".to_string(), keywords.clone());
        }

        map.insert("PageCount".to_string(), self.page_count.to_string());
        map.insert("PDFVersion".to_string(), self.pdf_version.clone());

        map
    }
}

pub fn extract_metadata<P: AsRef<Path>>(path: P) -> Result<PdfMetadata> {
    let doc = Document::load(path.as_ref()).context("Failed to load PDF file")?;

    let page_count = doc.get_pages().len() as u32;
    let pdf_version = doc.version.clone();

    let mut metadata = PdfMetadata {
        title: None,
        author: None,
        subject: None,
        creator: None,
        producer: None,
        creation_date: None,
        modification_date: None,
        keywords: None,
        page_count,
        pdf_version,
    };

    if let Ok(info_ref) = doc.trailer.get(b"Info") {
        if let Ok(obj_id) = info_ref.as_reference() {
            if let Ok(info_obj) = doc.get_object(obj_id) {
                if let Ok(info_dict) = info_obj.as_dict() {
                    metadata.title = get_string_from_dict(info_dict, b"Title");
                    metadata.author = get_string_from_dict(info_dict, b"Author");
                    metadata.subject = get_string_from_dict(info_dict, b"Subject");
                    metadata.creator = get_string_from_dict(info_dict, b"Creator");
                    metadata.producer = get_string_from_dict(info_dict, b"Producer");
                    metadata.creation_date = get_string_from_dict(info_dict, b"CreationDate");
                    metadata.modification_date = get_string_from_dict(info_dict, b"ModDate");
                    metadata.keywords = get_string_from_dict(info_dict, b"Keywords");
                }
            }
        }
    }

    Ok(metadata)
}

fn get_string_from_dict(dict: &lopdf::Dictionary, key: &[u8]) -> Option<String> {
    dict.get(key)
        .ok()
        .and_then(|obj| obj.as_string().ok())
        .map(|s| s.to_string())
}