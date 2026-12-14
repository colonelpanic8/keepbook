use serde_json::Value;

use crate::config::TagResolver;
use crate::models::{TransactionAnnotation, TransactionStandardizedMetadata};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct VirtualTagHierarchy {
    pub tags: Vec<String>,
    pub subtags: Vec<String>,
}

pub(crate) fn has_explicit_annotation_hierarchy(
    annotation: Option<&TransactionAnnotation>,
) -> bool {
    annotation.is_some_and(|ann| ann.tags.is_some() || ann.subtags.is_some())
}

pub(crate) fn effective_transaction_hierarchy_with_resolver(
    annotation: Option<&TransactionAnnotation>,
    provider_hierarchy: Option<&VirtualTagHierarchy>,
    resolver: &TagResolver,
) -> VirtualTagHierarchy {
    if let Some(hierarchy) = explicit_annotation_hierarchy_with_resolver(annotation, resolver) {
        return hierarchy;
    }

    provider_hierarchy.cloned().unwrap_or_default()
}

pub(crate) fn effective_transaction_tags_with_resolver(
    annotation: Option<&TransactionAnnotation>,
    provider_hierarchy: &VirtualTagHierarchy,
    resolver: &TagResolver,
) -> Vec<String> {
    if let Some(hierarchy) = explicit_annotation_hierarchy_with_resolver(annotation, resolver) {
        return hierarchy.tags;
    }

    provider_hierarchy.tags.clone()
}

pub(crate) fn effective_transaction_subtags_with_resolver(
    annotation: Option<&TransactionAnnotation>,
    provider_hierarchy: &VirtualTagHierarchy,
    resolver: &TagResolver,
) -> Vec<String> {
    if let Some(hierarchy) = explicit_annotation_hierarchy_with_resolver(annotation, resolver) {
        return hierarchy.subtags;
    }

    provider_hierarchy.subtags.clone()
}

pub(crate) fn provider_virtual_tag_hierarchy_with_resolver(
    metadata: Option<&TransactionStandardizedMetadata>,
    synchronizer_data: &Value,
    resolver: &TagResolver,
) -> VirtualTagHierarchy {
    let mut labels = Vec::new();

    if let Some(category_path) = synchronizer_data
        .get("category")
        .and_then(|value| value.as_array())
    {
        for value in category_path {
            if let Some(label) = value
                .as_str()
                .and_then(|value| resolver.canonical_provider_label(value))
            {
                push_unique(&mut labels, label);
            }
        }
    }

    if let Some(label) = synchronizer_data
        .get("etu_standard_expense_category_code")
        .and_then(|value| value.as_str())
        .and_then(|value| resolver.canonical_provider_label(value))
    {
        push_unique(&mut labels, label);
    }

    if let Some(label) = metadata
        .and_then(|metadata| metadata.merchant_category_label.as_deref())
        .and_then(|value| resolver.canonical_provider_label(value))
    {
        push_unique(&mut labels, label);
    }

    if labels.is_empty() {
        return VirtualTagHierarchy::default();
    }

    hierarchy_for_labels_with_resolver(labels, resolver)
}

fn explicit_annotation_hierarchy_with_resolver(
    annotation: Option<&TransactionAnnotation>,
    resolver: &TagResolver,
) -> Option<VirtualTagHierarchy> {
    let annotation = annotation?;
    if annotation.tags.is_none() && annotation.subtags.is_none() {
        return None;
    }

    let mut hierarchy = VirtualTagHierarchy::default();
    if let Some(tags) = &annotation.tags {
        for tag in tags {
            let Some(label) = resolver.canonical_label(tag) else {
                continue;
            };
            let roots = resolver.root_tags_for(&label);
            for root in &roots {
                push_unique(&mut hierarchy.tags, root.clone());
            }
            if !roots.iter().any(|root| root.eq_ignore_ascii_case(&label)) {
                push_unique(&mut hierarchy.subtags, label);
            }
        }
    }

    if let Some(subtags) = &annotation.subtags {
        for subtag in subtags {
            let Some(label) = resolver.canonical_label(subtag) else {
                continue;
            };
            for root in resolver.parent_root_tags_for(&label) {
                push_unique(&mut hierarchy.tags, root);
            }
            if !hierarchy
                .tags
                .iter()
                .any(|tag| tag.eq_ignore_ascii_case(&label))
            {
                push_unique(&mut hierarchy.subtags, label);
            }
        }
    }

    Some(hierarchy)
}

fn hierarchy_for_labels_with_resolver(
    labels: Vec<String>,
    resolver: &TagResolver,
) -> VirtualTagHierarchy {
    let labels = resolver.canonicalize_labels(labels);
    let mut hierarchy = VirtualTagHierarchy::default();

    for label in &labels {
        let roots = resolver.root_tags_for(label);
        for root in roots {
            push_unique(&mut hierarchy.tags, root);
        }
    }

    for label in labels {
        if !hierarchy
            .tags
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case(&label))
        {
            push_unique(&mut hierarchy.subtags, label);
        }
    }

    hierarchy
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if value.trim().is_empty() {
        return;
    }
    if !values
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&value))
    {
        values.push(value);
    }
}

#[cfg(test)]
#[path = "../../tests/unit/app/classification_tests.rs"]
mod classification_tests;
