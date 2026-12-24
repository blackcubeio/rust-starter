//! What the header and the footer share: the home link of the current language and the entries of a menu.

use axum_cms::CmsException;
use blackcube_dcore::Element;
use blackcube_dcore::hazeltree::{HazeltreeEntity, HazeltreeModel};
use blackcube_dcore::models::{content, menu};
use sea_orm::ColumnTrait;

use super::WidgetContext;
use crate::php;

/// An entry of a menu.
pub struct NavItem {
    pub name: String,
    pub route: String,
    pub url: Option<String>,
}

/// The entries of the menu of a name in the language of the request: the ones that have a route.
pub async fn nav_items(context: &WidgetContext, menu_name: &str) -> Result<Vec<NavItem>, CmsException> {
    let roots = menu::Entity::find_hazeltree()
        .roots()
        .filter(menu::Column::Name.eq(menu_name))
        .filter(menu::Column::LanguageId.eq(context.locale.as_str()));
    let menu_root = context.records.navigate(roots)?.one().await?;
    let mut nav_items: Vec<NavItem> = Vec::new();

    if let Some(menu_root) = menu_root {
        let entries = menu_root.relative_query().children();

        for menu_item in context.records.navigate(entries)?.all().await? {
            if let Some(route) = menu_item.route.filter(|route| php::is_filled(route)) {
                nav_items.push(NavItem {
                    name: menu_item.name,
                    route,
                    url: None,
                });
            }
        }

        let routes: Vec<&str> = nav_items.iter().map(|nav_item| nav_item.route.as_str()).collect();
        let urls = context.records.urls(&routes).await?;

        for nav_item in &mut nav_items {
            nav_item.url = urls.get(&nav_item.route).cloned().flatten();
        }
    }

    Ok(nav_items)
}

/// The address of the home page of the language of the request, `/` when the language has none.
pub async fn home_url(context: &WidgetContext) -> Result<String, CmsException> {
    let tree_root = context
        .records
        .query::<content::Entity>()
        .filter(content::Column::Id.eq(1))
        .one()
        .await?;
    let lang_root = match tree_root {
        Some(tree_root) => {
            let children = tree_root
                .relative_query()
                .children()
                .filter(content::Column::LanguageId.eq(context.locale.as_str()));

            context.records.navigate(children)?.one().await?
        }
        None => None,
    };
    let link = match lang_root {
        Some(lang_root) => Element::from(lang_root).link(&context.records).await?,
        None => None,
    };

    Ok(link.map_or_else(|| "/".to_owned(), |link| link.href()))
}
