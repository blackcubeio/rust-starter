//! The tree an element lives in: a content walks the tree of the contents, a tag the one of the tags.

use blackcube_dcore::hazeltree::HazeltreeModel;
use blackcube_dcore::{DcoreError, Element, Records};

/// The element, then its ancestors from the closest one to the root.
pub async fn lineage(records: &Records, element: &Element) -> Result<Vec<Element>, DcoreError> {
    Ok(match element {
        Element::Content(content) => {
            let navigation = content
                .relative_query()
                .parent()
                .include_ancestors()
                .include_self()
                .reverse();

            elements(records.navigate(navigation)?.all().await?)
        }
        Element::Tag(tag) => {
            let navigation = tag
                .relative_query()
                .parent()
                .include_ancestors()
                .include_self()
                .reverse();

            elements(records.navigate(navigation)?.all().await?)
        }
    })
}

/// The direct children of an element, in the order of the tree.
pub async fn children(records: &Records, element: &Element) -> Result<Vec<Element>, DcoreError> {
    Ok(match element {
        Element::Content(content) => elements(records.navigate(content.relative_query().children())?.all().await?),
        Element::Tag(tag) => elements(records.navigate(tag.relative_query().children())?.all().await?),
    })
}

/// Every element under an element, in the order of the tree.
pub async fn descendants(records: &Records, element: &Element) -> Result<Vec<Element>, DcoreError> {
    Ok(match element {
        Element::Content(content) => {
            let navigation = content.relative_query().children().include_descendants();

            elements(records.navigate(navigation)?.all().await?)
        }
        Element::Tag(tag) => {
            let navigation = tag.relative_query().children().include_descendants();

            elements(records.navigate(navigation)?.all().await?)
        }
    })
}

/// The sibling right before an element.
pub async fn previous_sibling(records: &Records, element: &Element) -> Result<Option<Element>, DcoreError> {
    Ok(match element {
        Element::Content(content) => {
            let navigation = content.relative_query().siblings().previous();

            records.navigate(navigation)?.one().await?.map(Element::from)
        }
        Element::Tag(tag) => {
            let navigation = tag.relative_query().siblings().previous();

            records.navigate(navigation)?.one().await?.map(Element::from)
        }
    })
}

/// The sibling right after an element.
pub async fn next_sibling(records: &Records, element: &Element) -> Result<Option<Element>, DcoreError> {
    Ok(match element {
        Element::Content(content) => {
            let navigation = content.relative_query().siblings().next();

            records.navigate(navigation)?.one().await?.map(Element::from)
        }
        Element::Tag(tag) => {
            let navigation = tag.relative_query().siblings().next();

            records.navigate(navigation)?.one().await?.map(Element::from)
        }
    })
}

/// The URL of each element that has one, by its route.
pub async fn urls(
    records: &Records,
    elements: &[Element],
) -> Result<std::collections::HashMap<String, Option<String>>, DcoreError> {
    let routes: Vec<String> = elements.iter().map(|element| element.route().to_string()).collect();
    let routes: Vec<&str> = routes.iter().map(String::as_str).collect();

    records.urls(&routes).await
}

fn elements<M>(records: Vec<M>) -> Vec<Element>
where
    Element: From<M>,
{
    records.into_iter().map(Element::from).collect()
}
