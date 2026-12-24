use axum_cms::CmsException;
use blackcube_dcore::Element;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::tree;
use crate::views::*;

/// Previous and next siblings of the current page, from the third level of the tree.
pub struct PrevNext<'a> {
    pub element: &'a Element,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/prev-next.stpl")]
struct PrevNextView {
    prev_url: Option<String>,
    prev_name: String,
    next_url: Option<String>,
    next_name: String,
}

impl PrevNext<'_> {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        Ok(match self.element.level() >= 3 {
            true => {
                let prev = tree::previous_sibling(&context.records, self.element).await?;
                let next = tree::next_sibling(&context.records, self.element).await?;

                render_links(context, prev.as_ref(), next.as_ref()).await?
            }
            false => String::new(),
        })
    }
}

/// The two links, nothing when neither node has an address.
async fn render_links(
    context: &WidgetContext,
    prev: Option<&Element>,
    next: Option<&Element>,
) -> Result<String, CmsException> {
    let prev_url = node_url(context, prev).await?;
    let next_url = node_url(context, next).await?;

    Ok(match prev_url.is_some() || next_url.is_some() {
        true => {
            let view = PrevNextView {
                prev_url,
                prev_name: prev.map(Element::name).unwrap_or_default().to_owned(),
                next_url,
                next_name: next.map(Element::name).unwrap_or_default().to_owned(),
            };

            view.render_once()?
        }
        false => String::new(),
    })
}

async fn node_url(context: &WidgetContext, node: Option<&Element>) -> Result<Option<String>, CmsException> {
    let link = match node {
        Some(node) => node.link(&context.records).await?,
        None => None,
    };

    Ok(link.map(|link| link.href()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let both = PrevNextView {
            prev_url: Some("/fr/avant".to_owned()),
            prev_name: "Avant & \"après\"".to_owned(),
            next_url: Some("/fr/apres".to_owned()),
            next_name: "L'après <suite>".to_owned(),
        };
        let next_only = PrevNextView {
            prev_url: None,
            prev_name: String::new(),
            next_url: Some("/fr/apres".to_owned()),
            next_name: "Après".to_owned(),
        };

        assert_markup!(both.render_once().unwrap(), "prev-next");
        assert_markup!(next_only.render_once().unwrap(), "prev-next-next");
    }
}
