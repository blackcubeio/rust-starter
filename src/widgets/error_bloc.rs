use axum::http::StatusCode;
use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// An error, as the bloc details it.
struct Cause {
    code: String,
    message: String,
    name: &'static str,
    stack: String,
}

/// Error bloc: the HTTP code, the requested path and, when it is given, the detail of the error.
pub struct ErrorBloc {
    pub bloc: ElasticReader,
    /// The error to detail, `None` to keep it from the visitor.
    pub exception: Option<CmsException>,
    pub http_code: Option<StatusCode>,
    pub path: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/error.stpl")]
struct ErrorView {
    http_code: Option<u16>,
    label: &'static str,
    description: String,
    path: String,
    url_label: &'static str,
    causes: Vec<Cause>,
    home_label: &'static str,
}

impl ErrorBloc {
    pub fn new(bloc: ElasticReader) -> ErrorBloc {
        ErrorBloc {
            bloc,
            exception: None,
            http_code: None,
            path: String::new(),
        }
    }

    pub async fn render(&self, context: &WidgetContext) -> Result<String, CmsException> {
        let french = context.locale == "fr";
        let http_code = self.http_code.map(|http_code| http_code.as_u16());
        let view = ErrorView {
            http_code,
            label: match (http_code, context.locale.as_str()) {
                (Some(404), "fr") => "Page introuvable",
                (Some(404), "en") => "Page not found",
                (Some(500), "fr") => "Erreur interne",
                (Some(500), "en") => "Internal error",
                (_, "fr") => "Erreur",
                _ => "Error",
            },
            description: self.bloc.rich("description"),
            path: self.path.clone(),
            url_label: match french {
                true => "URL :",
                false => "URL:",
            },
            causes: self.causes(),
            home_label: match french {
                true => "Retour à l'accueil →",
                false => "Back to home →",
            },
        };

        Ok(view.render_once()?)
    }

    /// The error the page answers.
    fn causes(&self) -> Vec<Cause> {
        self.exception
            .iter()
            .map(|exception| Cause {
                code: String::new(),
                message: exception.message().to_owned(),
                name: "CmsException",
                stack: String::new(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let error = ErrorView {
            http_code: Some(500),
            label: "Erreur interne",
            description: "<p>Une description.</p>".to_owned(),
            path: "/fr/page?a=<b>&c=\"d\"".to_owned(),
            url_label: "URL :",
            causes: vec![Cause {
                code: String::new(),
                message: "Essai de <panne>".to_owned(),
                name: "CmsException",
                stack: String::new(),
            }],
            home_label: "Retour à l'accueil →",
        };
        let bare = ErrorView {
            http_code: None,
            label: "Erreur",
            description: String::new(),
            path: String::new(),
            url_label: "URL :",
            causes: Vec::new(),
            home_label: "Retour à l'accueil →",
        };

        assert_markup!(error.render_once().unwrap(), "error");
        assert_markup!(bare.render_once().unwrap(), "error-bare");
    }
}
