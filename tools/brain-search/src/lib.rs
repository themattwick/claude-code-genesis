//! brain-search: wyszukiwarka notatek BRAIN (BM25 + synonimy + polski stemmer), bez zewnętrznych bibliotek.
pub mod config;
pub mod error;
pub mod index;
pub mod json;
pub mod notes;
pub mod search;
pub mod store;
pub mod synonyms;
pub mod text;
pub mod toml;
