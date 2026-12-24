use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

/// Code bloc: a source listing with its file name and its language, highlighted by the front.
pub struct Code {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/code.stpl")]
struct CodeView {
    language: String,
    filename: String,
    code: String,
}

impl Code {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = CodeView {
            language: self.bloc.text_or("language", "plaintext"),
            filename: self.bloc.text("filename"),
            code: self.bloc.text("code"),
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
        let code = CodeView {
            language: "php".to_owned(),
            filename: "src/Index.php".to_owned(),
            code: "<?php\necho 'a' . \"b\" && $x < 3;\n".to_owned(),
        };

        assert_markup!(code.render_once().unwrap(), "code");
    }
}
