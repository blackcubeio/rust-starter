use axum_cms::CmsException;
use blackcube_dcore::Element;

use super::{ElasticReader, merge};
use crate::widgets::{
    Callout, Code, Contact, Content, Cta, ErrorBloc, Faq, Faqs, Feature, Features, Hero, Image, Images, Media, Section,
    Stat, Stats, Widget, WidgetContext,
};

/// The widget of a CMS element, by the name of its elastic schema: the hero of its page.
pub fn convert(context: &WidgetContext, element: &Element) -> Option<Widget> {
    let bloc = context.read(element);

    widget_of(schema_name(context, &bloc).as_deref(), bloc)
}

/// The widgets of a page, in the order of its blocs. A group of FAQs takes the Section bloc right before it as its
/// title.
pub async fn convert_all(context: &WidgetContext, element: &Element) -> Result<Vec<Widget>, CmsException> {
    let blocs: Vec<ElasticReader> = element
        .blocs(&context.records)
        .all()
        .await?
        .iter()
        .map(|bloc| context.read(bloc))
        .collect();
    let mut widgets: Vec<Widget> = Vec::new();

    for run in merge(blocs) {
        let mut widget = convert_run(context, run);

        if let Some(Widget::Faqs(Faqs { header, .. })) = &mut widget
            && let Some(Widget::Section(section)) = widgets.last()
        {
            *header = Some(section.bloc.clone());
            widgets.pop();
        }
        if let Some(widget) = widget {
            widgets.push(widget);
        }
    }

    Ok(widgets)
}

fn convert_run(context: &WidgetContext, mut run: Vec<ElasticReader>) -> Option<Widget> {
    let schema_name = schema_name(context, &run[0]);

    match run.len() > 1 {
        true => group_of(schema_name.as_deref(), run),
        false => widget_of(schema_name.as_deref(), run.remove(0)),
    }
}

fn widget_of(schema_name: Option<&str>, bloc: ElasticReader) -> Option<Widget> {
    match schema_name {
        Some("hero") => Some(Widget::Hero(Hero { bloc })),
        Some("section") => Some(Widget::Section(Section { bloc })),
        Some("content") => Some(Widget::Content(Content { bloc })),
        Some("code") => Some(Widget::Code(Code { bloc })),
        Some("callout") => Some(Widget::Callout(Callout { bloc })),
        Some("image") => Some(Widget::Image(Image { bloc })),
        Some("media") => Some(Widget::Media(Media { bloc })),
        Some("faq") => Some(Widget::Faq(Faq { bloc })),
        Some("cta") => Some(Widget::Cta(Cta { bloc })),
        Some("contact") => Some(Widget::Contact(Box::new(Contact::new(bloc)))),
        Some("feature") => Some(Widget::Feature(Feature { bloc })),
        Some("stat") => Some(Widget::Stat(Stat { bloc })),
        Some("error") => Some(Widget::ErrorBloc(ErrorBloc::new(bloc))),
        _ => None,
    }
}

fn group_of(schema_name: Option<&str>, blocs: Vec<ElasticReader>) -> Option<Widget> {
    match schema_name {
        Some("feature") => Some(Widget::Features(Features { blocs })),
        Some("image") => Some(Widget::Images(Images { blocs })),
        Some("stat") => Some(Widget::Stats(Stats { blocs })),
        Some("faq") => Some(Widget::Faqs(Faqs { blocs, header: None })),
        _ => None,
    }
}

/// The name of the schema of a bloc in lower case.
fn schema_name(context: &WidgetContext, bloc: &ElasticReader) -> Option<String> {
    bloc.schema_id()
        .and_then(|schema_id| context.schemas.get(schema_id))
        .map(|schema| schema.record.name.to_lowercase())
}
