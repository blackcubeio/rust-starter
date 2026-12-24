use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Feature group: the consecutive Feature blocs, two cards per row up to two blocs, three beyond.
pub struct Features {
    pub blocs: Vec<ElasticReader>,
}

/// A card of the group.
struct FeatureCard {
    icon: String,
    /// What a card without an icon bears.
    rank: String,
    title: String,
    description: String,
    link: Option<Link>,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/features.stpl")]
struct FeaturesView {
    card_class: &'static str,
    features: Vec<FeatureCard>,
}

impl Features {
    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let link_label = context.translate("Learn more", "app-common").await?;
        let mut features = Vec::new();

        for (index, bloc) in self.blocs.iter().enumerate() {
            features.push(FeatureCard {
                icon: bloc.svg(context, "icon", "w-5 h-5").await?,
                rank: format!("{:02}", index + 1),
                title: bloc.html("title"),
                description: bloc.html("description"),
                link: bloc.link(context, "", Some(&link_label)).await?,
            });
        }

        let view = FeaturesView {
            card_class: card_class(self.blocs.len()),
            features,
        };

        Ok(view.render_once()?)
    }
}

/// The width of a card, by the number of cards of the group.
fn card_class(count: usize) -> &'static str {
    match count <= 2 {
        true => "w-full md:w-1/2 px-3 py-3",
        false => "w-full md:w-1/2 lg:w-1/3 px-3 py-3",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let features = FeaturesView {
            card_class: card_class(3),
            features: vec![
                FeatureCard {
                    icon: "<svg class=\"w-5 h-5\"></svg>".to_owned(),
                    rank: "01".to_owned(),
                    title: "A".to_owned(),
                    description: "a".to_owned(),
                    link: Some(Link {
                        label: "En savoir plus".to_owned(),
                        url: "/fr/a".to_owned(),
                    }),
                },
                FeatureCard {
                    icon: String::new(),
                    rank: "02".to_owned(),
                    title: String::new(),
                    description: "b".to_owned(),
                    link: None,
                },
                FeatureCard {
                    icon: String::new(),
                    rank: "03".to_owned(),
                    title: "C".to_owned(),
                    description: String::new(),
                    link: None,
                },
            ],
        };

        assert_markup!(features.render_once().unwrap(), "features");
        assert_eq!(card_class(2), "w-full md:w-1/2 px-3 py-3");
    }
}
