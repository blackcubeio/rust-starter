use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;

/// Stat group: the consecutive Stat blocs in a grid.
pub struct Stats {
    pub blocs: Vec<ElasticReader>,
}

struct Figure {
    title: String,
    description: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/stats.stpl")]
struct StatsView {
    stats: Vec<Figure>,
}

impl Stats {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = StatsView {
            stats: self
                .blocs
                .iter()
                .map(|bloc| Figure {
                    title: bloc.html("title"),
                    description: bloc.html("description"),
                })
                .collect(),
        };

        Ok(view.render_once()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let stats = StatsView {
            stats: vec![
                Figure {
                    title: "42".to_owned(),
                    description: "projets".to_owned(),
                },
                Figure {
                    title: String::new(),
                    description: "sans chiffre".to_owned(),
                },
            ],
        };

        assert_markup!(stats.render_once().unwrap(), "stats");
    }
}
