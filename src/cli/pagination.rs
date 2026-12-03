//! Shared pagination and formatting helpers for CLI list commands.

use colored::Colorize;
use serde::Serialize;

use crate::models::Paginated;

/// The maximum page size the Bitbucket API accepts.
pub(crate) const MAX_LIMIT: u32 = 100;

/// Cap a requested limit at [`MAX_LIMIT`], returning the effective value and
/// whether it was reduced.
pub(crate) fn cap_limit(limit: u32) -> (u32, bool) {
    if limit > MAX_LIMIT {
        (MAX_LIMIT, true)
    } else {
        (limit, false)
    }
}

/// Cap `--limit` at [`MAX_LIMIT`], printing a notice (in table mode only) when
/// the requested value is reduced. This is the single limit policy for every
/// paginated command.
pub(crate) fn effective_limit(limit: u32) -> u32 {
    let (capped, was_capped) = cap_limit(limit);
    if was_capped && !super::output_json() {
        println!(
            "{} --limit capped at {} (the Bitbucket API maximum)",
            "ℹ".blue(),
            MAX_LIMIT
        );
    }
    capped
}

/// Where a listing stands: whether more results exist and the cursor that
/// fetches them (the query string of the API's `next` link).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PageMeta {
    pub has_more: bool,
    pub next_cursor: Option<String>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

impl PageMeta {
    /// The position of one fetched page.
    pub(crate) fn of<T>(page: &Paginated<T>) -> Self {
        Self {
            has_more: page.next.is_some(),
            next_cursor: page
                .next
                .as_deref()
                .and_then(|next| next.split_once('?'))
                .map(|(_, query)| query.to_owned()),
            page: page.page,
            size: page.size,
        }
    }

    /// A listing fetched whole: nothing more to page through.
    pub(crate) fn complete() -> Self {
        Self {
            has_more: false,
            next_cursor: None,
            page: None,
            size: None,
        }
    }
}

/// The JSON of a listing: the bare array of `values`, or with `page_info` an
/// object that also says whether more results exist and how to fetch them.
pub(crate) fn listing_json<T: Serialize>(
    values: &[T],
    meta: &PageMeta,
    page_info: bool,
) -> serde_json::Value {
    if !page_info {
        return serde_json::json!(values);
    }
    serde_json::json!({
        "values": values,
        "has_more": meta.has_more,
        "next_cursor": meta.next_cursor,
        "page": meta.page,
        "size": meta.size,
    })
}

/// Print a listing as JSON, honouring the global `--page-info` flag.
pub(crate) fn print_listing<T: Serialize>(values: &[T], meta: &PageMeta) -> anyhow::Result<()> {
    super::print_json(&listing_json(values, meta, super::page_info()))
}

/// The table-mode hint printed under a listing that has more results.
pub(crate) fn more_hint(meta: &PageMeta) -> Option<String> {
    let cursor = meta.next_cursor.as_deref()?;
    Some(format!(
        "{} More results available; fetch them with --cursor '{}'",
        "ℹ".blue(),
        cursor
    ))
}

/// Format a byte count into a short human-readable string (decimal KB/MB/…).
pub(crate) fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.1} {}", size, UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_LIMIT, PageMeta, cap_limit, format_size, listing_json};
    use crate::models::Paginated;
    use serde_json::json;

    fn page(next: Option<&str>) -> Paginated<u32> {
        Paginated {
            size: Some(30),
            page: Some(1),
            pagelen: Some(25),
            next: next.map(str::to_owned),
            previous: None,
            values: vec![1, 2],
        }
    }

    #[test]
    fn page_meta_takes_the_query_of_the_next_link_as_the_cursor() {
        let meta = PageMeta::of(&page(Some(
            "https://api.bitbucket.org/2.0/repositories/a/b/pullrequests/1/activity?ctx=abc&pagelen=25",
        )));
        assert!(meta.has_more);
        assert_eq!(meta.next_cursor.as_deref(), Some("ctx=abc&pagelen=25"));
    }

    #[test]
    fn page_meta_without_a_next_link_has_no_more() {
        let meta = PageMeta::of(&page(None));
        assert!(!meta.has_more);
        assert_eq!(meta.next_cursor, None);
        assert!(!PageMeta::complete().has_more);
    }

    #[test]
    fn listing_json_is_the_bare_array_without_page_info() {
        let meta = PageMeta::of(&page(Some("https://x/y?page=2")));
        assert_eq!(listing_json(&[1, 2], &meta, false), json!([1, 2]));
    }

    #[test]
    fn listing_json_with_page_info_wraps_values_and_says_how_to_continue() {
        let meta = PageMeta::of(&page(Some("https://x/y?page=2&pagelen=25")));
        assert_eq!(
            listing_json(&[1, 2], &meta, true),
            json!({
                "values": [1, 2],
                "has_more": true,
                "next_cursor": "page=2&pagelen=25",
                "page": 1,
                "size": 30
            })
        );
        assert_eq!(
            listing_json(&[1], &PageMeta::complete(), true),
            json!({"values": [1], "has_more": false, "next_cursor": null, "page": null, "size": null})
        );
    }

    #[test]
    fn cap_limit_passes_through_at_or_below_max() {
        assert_eq!(cap_limit(25), (25, false));
        assert_eq!(cap_limit(MAX_LIMIT), (MAX_LIMIT, false));
    }

    #[test]
    fn cap_limit_reduces_above_max() {
        assert_eq!(cap_limit(101), (MAX_LIMIT, true));
        assert_eq!(cap_limit(1000), (MAX_LIMIT, true));
    }

    #[test]
    fn format_size_uses_bytes_below_1k() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
    }

    #[test]
    fn format_size_scales_to_larger_units() {
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(5 * 1024 * 1024 * 1024), "5.0 GB");
    }
}
