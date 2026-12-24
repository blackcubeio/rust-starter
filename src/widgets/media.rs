use std::sync::LazyLock;

use axum_cms::CmsException;
use sailfish::TemplateSimple;

use super::WidgetContext;
use crate::helpers::ElasticReader;
use crate::views::*;

use regex::Regex;

use crate::php;

static YOUTUBE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:youtube\.com/watch\?v=|youtu\.be/|youtube\.com/embed/)([A-Za-z0-9_-]+)").expect("a valid pattern")
});
static VIMEO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:vimeo\.com/(?:video/)?|player\.vimeo\.com/video/)(\d+)").expect("a valid pattern")
});

/// Media bloc: a video or a sound of a hosting service, embedded in its player.
pub struct Media {
    pub bloc: ElasticReader,
}

/// A media of a hosting service in its player.
struct Player {
    /// The height of a sound player in pixels; `None` for a video, on 16:9.
    height: Option<u32>,
    name: &'static str,
    url: String,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/media.stpl")]
struct MediaView {
    player: Option<Player>,
    player_title: String,
    has_caption: bool,
    title: String,
    description: String,
}

impl Media {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let url = self.bloc.html("url");
        let title = self.bloc.html("title");
        let description = self.bloc.rich("description");
        let player = (url.is_empty() == false).then(|| player(&url));
        let view = MediaView {
            player_title: match (title.is_empty(), &player) {
                (true, Some(player)) => player.name.to_owned(),
                _ => title.clone(),
            },
            player,
            has_caption: title.is_empty() == false || description.is_empty() == false,
            title,
            description,
        };

        Ok(view.render_once()?)
    }
}

fn player(url: &str) -> Player {
    let youtube = YOUTUBE.captures(url);
    let vimeo = VIMEO.captures(url);

    match (youtube, vimeo) {
        (Some(youtube), _) => Player {
            name: "youtube",
            url: format!("https://www.youtube.com/embed/{}", &youtube[1]),
            height: None,
        },
        (None, Some(vimeo)) => Player {
            name: "vimeo",
            url: format!("https://player.vimeo.com/video/{}", &vimeo[1]),
            height: None,
        },
        _ if url.contains("open.spotify.com") => Player {
            name: "spotify",
            url: url.replace("open.spotify.com/", "open.spotify.com/embed/"),
            height: Some(152),
        },
        _ if url.contains("soundcloud.com") => Player {
            name: "soundcloud",
            url: format!(
                "https://w.soundcloud.com/player/?url={}&color=%231a66b3&auto_play=false",
                php::urlencode(url)
            ),
            height: Some(166),
        },
        _ => Player {
            name: "unknown",
            url: url.to_owned(),
            height: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assert_markup;

    #[test]
    fn writes_the_markup_of_the_nestjs_starter() {
        let video = MediaView {
            player: Some(player("https://youtu.be/abc_-123?t=4")),
            player_title: "Un <em>titre</em>".to_owned(),
            has_caption: true,
            title: "Un <em>titre</em>".to_owned(),
            description: "<p>Une description.</p>".to_owned(),
        };
        let sound = MediaView {
            player: Some(player("https://soundcloud.com/a/b c")),
            player_title: "soundcloud".to_owned(),
            has_caption: false,
            title: String::new(),
            description: String::new(),
        };
        let bare = MediaView {
            player: None,
            player_title: String::new(),
            has_caption: true,
            title: String::new(),
            description: "<p>Une description.</p>".to_owned(),
        };

        assert_markup!(video.render_once().unwrap(), "media-video");
        assert_markup!(sound.render_once().unwrap(), "media-sound");
        assert_markup!(bare.render_once().unwrap(), "media-bare");
    }

    #[test]
    fn finds_the_player_of_an_address() {
        let players: Vec<(&str, String, Option<u32>)> = [
            "https://www.youtube.com/watch?v=abc",
            "https://vimeo.com/video/123",
            "https://player.vimeo.com/video/456",
            "https://open.spotify.com/track/xyz",
            "https://example.org/film.mp4",
        ]
        .iter()
        .map(|url| player(url))
        .map(|player| (player.name, player.url, player.height))
        .collect();

        assert_eq!(
            players,
            [
                ("youtube", "https://www.youtube.com/embed/abc".to_owned(), None),
                ("vimeo", "https://player.vimeo.com/video/123".to_owned(), None),
                ("vimeo", "https://player.vimeo.com/video/456".to_owned(), None),
                (
                    "spotify",
                    "https://open.spotify.com/embed/track/xyz".to_owned(),
                    Some(152)
                ),
                ("unknown", "https://example.org/film.mp4".to_owned(), None),
            ]
        );
    }
}
