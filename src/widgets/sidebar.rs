use std::collections::HashMap;

use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::views::*;

use blackcube_dcore::Element;

use crate::{php, tree};

/// A link of the sidebar: the name is encoded here, as the view of the Yii starter encodes it before its tag does.
pub(super) struct SidebarLink {
    pub name: String,
    pub url: Option<String>,
}

/// A section of the sidebar and its pages.
struct SidebarGroup {
    name: String,
    url: Option<String>,
    items: Vec<SidebarLink>,
}

/// Sidebar of a page: the sections of the current language root and their pages.
pub struct Sidebar<'a> {
    pub element: &'a Element,
    pub title: &'a str,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/sidebar.stpl")]
struct SidebarView {
    title: String,
    groups: Vec<SidebarGroup>,
}

impl Sidebar<'_> {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let lineage = tree::lineage(&context.records, self.element).await?;
        let tree_root = lineage.last().unwrap_or(self.element);
        let lang_root = tree::children(&context.records, tree_root)
            .await?
            .into_iter()
            .find(|child| child.language_id() == Some(context.locale.as_str()));

        Ok(match lang_root {
            Some(lang_root) => self.render_groups(context, &lang_root).await?,
            None => String::new(),
        })
    }

    async fn render_groups(&self, context: &WidgetContext, lang_root: &Element) -> Result<String, CmsException> {
        let lang_root_level = lang_root.level();
        let tree_nodes: Vec<Element> = tree::descendants(&context.records, lang_root)
            .await?
            .into_iter()
            .filter(|tree_node| tree_node.level() <= lang_root_level + 2)
            .collect();
        let urls = tree::urls(&context.records, &tree_nodes).await?;
        let mut groups: Vec<SidebarGroup> = Vec::new();

        for tree_node in &tree_nodes {
            let link = sidebar_link(tree_node, &urls);

            if tree_node.level() == lang_root_level + 1 {
                groups.push(SidebarGroup {
                    name: link.name,
                    url: link.url,
                    items: Vec::new(),
                });
            } else if let (true, Some(group)) = (link.url.is_some(), groups.last_mut()) {
                group.items.push(link);
            }
        }

        let view = SidebarView {
            title: match php::is_filled(self.title) {
                true => encode(self.title),
                false => String::new(),
            },
            groups,
        };

        Ok(view.render_once()?)
    }
}

/// The name of a node and its address, `None` without a slug.
pub(super) fn sidebar_link(node: &Element, urls: &HashMap<String, Option<String>>) -> SidebarLink {
    SidebarLink {
        name: encode(node.name()),
        url: urls.get(&node.route().to_string()).cloned().flatten(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let link = |name: &str, url: &str| SidebarLink {
            name: encode(name),
            url: Some(url.to_owned()),
        };
        let sidebar = SidebarView {
            title: encode("Titre & sous-titre"),
            groups: vec![
                SidebarGroup {
                    name: encode("Groupe <un>"),
                    url: Some("/fr/groupe".to_owned()),
                    items: vec![link("A & B", "/fr/groupe/a"), link("C", "/fr/groupe/c")],
                },
                SidebarGroup {
                    name: "Sans lien".to_owned(),
                    url: None,
                    items: Vec::new(),
                },
            ],
        };
        let bare = SidebarView {
            title: String::new(),
            groups: Vec::new(),
        };

        assert_markup!(sidebar.render_once().unwrap(), "sidebar");
        assert_markup!(bare.render_once().unwrap(), "sidebar-bare");
    }
}
