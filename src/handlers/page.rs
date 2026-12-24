use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::response::Html;
use axum_cms::{CmsElement, CmsException, CmsLocale, CmsScope, CmsUri, CmsXeo, CsrfToken};
use blackcube_dcore::Element;
use blackcube_ssr::quill;
use blackcube_ssr::{RequestUri, XeoInjection};
use sailfish::TemplateSimple;

use crate::helpers::{convert, convert_all};
use crate::layout::Layout;
use crate::php;
use crate::site::{DEFAULT_LOCALE, Site};
use crate::translator::Translator;
use crate::views::encode;
use crate::widgets::{Footer, Header, PrevNext, Sidebar, Widget, WidgetContext};

/// What a handler of the site takes of a request of the CMS.
pub struct PageRequest {
    pub csrf_token: String,
    pub element: Element,
    pub site: Site,
    pub uri: RequestUri,
    pub xeo: Option<XeoInjection>,
    context: WidgetContext,
}

impl FromRequestParts<Site> for PageRequest {
    type Rejection = CmsException;

    async fn from_request_parts(parts: &mut Parts, site: &Site) -> Result<PageRequest, CmsException> {
        let CmsElement(element) = CmsElement::from_request_parts(parts, site).await?;
        let CmsScope(scope) = CmsScope::from_request_parts(parts, site).await?;
        let CmsLocale(locale) = CmsLocale::from_request_parts(parts, site).await?;
        let CmsUri(uri) = CmsUri::from_request_parts(parts, site).await?;
        let CmsXeo(xeo) = CmsXeo::from_request_parts(parts, site).await?;
        let CsrfToken(csrf_token) = CsrfToken::from_request_parts(parts, site).await?;
        let locale = locale.unwrap_or_else(|| DEFAULT_LOCALE.to_owned());

        Ok(PageRequest {
            csrf_token,
            element,
            site: site.clone(),
            uri,
            xeo,
            context: WidgetContext {
                translator: Translator::new(scope.database().clone(), site.table_prefix.clone(), locale.clone()),
                locale,
                schemas: scope.elastic_schemas().await?,
                records: scope.entities(),
            },
        })
    }
}

/// A page being built: its element, the widget of its hero and the ones of its blocs.
pub struct Page {
    pub blocs: Vec<Widget>,
    pub context: WidgetContext,
    pub element: Element,
    pub hero: Option<Widget>,
    csrf_token: String,
    site: Site,
    xeo: Option<XeoInjection>,
}

/// What the view of a page writes: the header, the hero, the blocs, the footer and the values of the layout.
pub struct PageView {
    pub blocs: Vec<String>,
    pub footer: String,
    pub header: String,
    pub hero: String,
    pub layout: Layout,
}

impl Page {
    /// The page of an element, its hero and its blocs turned into widgets.
    pub async fn open(request: PageRequest) -> Result<Page, CmsException> {
        Ok(Page {
            blocs: convert_all(&request.context, &request.element).await?,
            hero: convert(&request.context, &request.element),
            context: request.context,
            element: request.element,
            csrf_token: request.csrf_token,
            site: request.site,
            xeo: request.xeo,
        })
    }

    /// The token of the visitor, to write in a form of the page.
    pub fn csrf_token(&self) -> &str {
        &self.csrf_token
    }

    /// The values of the view of the page.
    ///
    /// * `sidebar` — the sidebar of the page, written in the mobile drawer of the header too
    pub async fn render(&self, sidebar: &str) -> Result<PageView, CmsException> {
        let mut blocs = Vec::new();

        for bloc in &self.blocs {
            blocs.push(bloc.render(&self.context).await?);
        }

        let header = Header {
            element: &self.element,
            sidebar,
        };

        Ok(PageView {
            blocs,
            footer: Footer.render(&self.context).await?,
            header: header.render(&self.context).await?,
            hero: match &self.hero {
                Some(hero) => hero.render(&self.context).await?,
                None => String::new(),
            },
            layout: Layout::build(&self.site.assets, self.xeo.as_ref(), &self.csrf_token).await?,
        })
    }
}

#[derive(TemplateSimple)]
#[template(path = "page/index.stpl")]
struct PageTemplate {
    page: PageView,
    sidebar: String,
    prev_next: String,
}

/// Page handler: 3-column layout with sidebar, prev/next and table of contents.
pub async fn page(State(_site): State<Site>, request: PageRequest) -> Result<Html<String>, CmsException> {
    let page = Page::open(request).await?;
    let title = sidebar_title(&page);
    let sidebar = Sidebar {
        element: &page.element,
        title: &title,
    };
    let sidebar = sidebar.render(&page.context).await?;
    let prev_next = PrevNext { element: &page.element }.render(&page.context).await?;
    let view = PageTemplate {
        page: page.render(&sidebar).await?,
        sidebar,
        prev_next,
    };

    Ok(Html(view.render_once()?))
}

/// The title of the page without its tags, else the name of its element.
fn sidebar_title(page: &Page) -> String {
    let raw_title = quill::to_raw(&page.context.read(&page.element).text("title"), &[]);
    let title = php::trim(&raw_title);

    match title.is_empty() {
        true => page.element.name().to_owned(),
        false => title.to_owned(),
    }
}

/// The values of a page the tests of the handlers render their templates with: the ones `tests/golden/capture.cjs`
/// gives the views of the NestJS starter.
#[cfg(test)]
pub(super) fn sample_view() -> PageView {
    PageView {
        blocs: vec!["<section>un</section>".to_owned(), "<section>deux</section>".to_owned()],
        footer: "<footer>pied</footer>".to_owned(),
        header: "<header>en-tête</header>".to_owned(),
        hero: "<section>héros</section>".to_owned(),
        layout: Layout {
            body_scripts: vec!["<script src=\"/d.js\" type=\"module\" defer></script>".to_owned()],
            head_tags: vec![
                "<meta name=\"a\" content=\"b\">".to_owned(),
                "<link rel=\"icon\" href=\"/c\">".to_owned(),
            ],
            html_lang: "fr".to_owned(),
            page_title: "Titre & \"sous-titre\"".to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let page = PageTemplate {
            page: sample_view(),
            sidebar: "<nav>menu</nav>".to_owned(),
            prev_next: "<nav>suite</nav>".to_owned(),
        };
        let bare = PageTemplate {
            page: PageView {
                blocs: Vec::new(),
                hero: String::new(),
                ..sample_view()
            },
            sidebar: String::new(),
            prev_next: String::new(),
        };

        assert_markup!(page.render_once().unwrap(), "page");
        assert_markup!(bare.render_once().unwrap(), "page-bare");
    }
}
