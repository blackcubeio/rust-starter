# Blackcube Demo — Rust

Demonstration application for [Blackcube CMS](https://www.blackcube.io) in Rust, on axum. Use as a starting point.

[![License](https://img.shields.io/badge/license-BSD--3--Clause-blue.svg)](LICENSE.md)

## What this is

A **starter** — a point of departure, not a framework to follow.

Blackcube gives you **content**: structured entities ([blackcube-dcore](https://github.com/blackcubeio/rust-dcore)) and
routing that hands each public URL to your code ([blackcube-ssr](https://github.com/blackcubeio/rust-ssr),
[axum-cms](https://github.com/blackcubeio/axum-cms)). It ships no theme and no templates. This is not WordPress.

Everything under `src/` and `views/` — handlers, templates, helpers, widgets — is just **one example** of how to
render that content, here to get you running. **Modify it, replace it, or throw it away** and build the site you need.
There is no required structure and no rendering model to respect: the content comes from Blackcube, every choice about
how to display it is yours.

## What's included

Example handlers, ready to adapt or replace:

| Handler         | Route           | Role                                                     |
|-----------------|-----------------|----------------------------------------------------------|
| `landing`       | `landing`       | landing page                                             |
| `page`          | `page`          | page with a sidebar, previous/next and table of contents |
| `contact`       | `contact`       | page with the contact form, sent by mail                 |
| `not_found`     | `not-found`     | 404 error page                                           |
| `server_error`  | `server-error`  | 5xx error page                                           |
| `redirect_lang` | `redirect-lang` | language redirect at the root (`/` -> `/fr`)             |

Alongside them: the Sailfish templates (`views`), the bloc widgets (`src/widgets`), the helpers (`src/helpers`), the
contact form (`src/forms`) and the front (`assets/app`: Aurelia in enhance mode, Tailwind). All of it is a starting
point — keep what fits, change the rest.

The pages, the templates and the front are the ones of the [Yii starter](https://github.com/blackcubeio/starter): on
the same database, both write the same HTML.

## Related starters

This starter exists on five technologies, on the same database and the same content:

| Starter | |
|---|---|
| [Yii](https://github.com/blackcubeio/starter) | PHP, Yii3, PHP views. It creates the tables, imports the sample content and carries the admin panel |
| [Slim](https://github.com/blackcubeio/slim-starter) | PHP, Slim 4, Twig templates |
| [Laravel](https://github.com/blackcubeio/laravel-starter) | PHP, Laravel, Blade views |
| [NestJS](https://github.com/blackcubeio/nestjs-starter) | Node.js, NestJS, Eta views |

## Requirements

- Rust, the version `rust-version` names in `Cargo.toml`
- ICU with its development files, `pkg-config` and `clang`: see the installation page of `axum-cms`
- Node.js 26, to build the front
- MySQL / MariaDB: the database of a Blackcube CMS, with its tables and its content
- The files of the contents (images, icons)

## Installation

```sh
cp .env.example .env
```

| Variable                | Role                                                                                 |
|-------------------------|--------------------------------------------------------------------------------------|
| `APP_PORT`              | Port the application listens on (default `3000`)                                     |
| `APP_DEBUG`             | `true` details the errors                                                            |
| `APP_TIMEZONE`          | Time zone the publication dates of the contents are compared in, a name the database server knows (default: the one of that server) |
| `DB_HOST`               | Host of the database                                                                 |
| `DB_PORT`               | Port of the database                                                                 |
| `DB_DATABASE`           | Name of the database                                                                 |
| `DB_USER`               | User of the database                                                                 |
| `DB_PASSWORD`           | Password of the database                                                             |
| `DB_TABLE_PREFIX`       | Prefix of the tables, when they have one                                             |
| `FILESYSTEM_LOCAL_PATH` | Absolute path of the files of the contents                                           |
| `MAILJET_ENABLED`       | `true` sends the messages of the contact form                                        |
| `MAILJET_FROM`          | Sender of the mails                                                                  |
| `MAILJET_TO`            | Address the contact messages are sent to                                             |
| `MAILJET_API_KEY`       | Key of the Mailjet API                                                               |
| `MAILJET_API_SECRET`    | Secret of the Mailjet API                                                            |

This starter does not create the tables: they are the ones the migrations of `blackcube/dcore` create. The
[Yii starter](https://github.com/blackcubeio/starter) creates them and imports a sample content
(`php yii.php migrate:up`, `php yii.php app:seed`); this starter then reads the same database.
`FILESYSTEM_LOCAL_PATH` is the folder the panel stores the files in (`data/files` of the Yii starter).

## Build and run

```sh
cargo build --release    # server: target/release/starter-cms
./target/release/starter-cms
```

The built front is in the repository (`assets/app/dist-vite`). After a change in `assets/app/src` or in the classes of
a template:

```sh
npm install
npm run dist-clean       # front: vite build
```

The application listens on `127.0.0.1` and is meant to sit behind a proxy that forwards `Host`, `X-Forwarded-Host`,
`X-Forwarded-Proto` and `X-Forwarded-For`. It is started from its own folder: the built front and the cache of the
derived images are read under it. The templates are compiled into the binary.

## Administration

This starter has no administration panel. The content is managed with
[dboard](https://github.com/blackcubeio/dboard), on the same database: the
[Yii starter](https://github.com/blackcubeio/starter) carries it, the
[Slim](https://github.com/blackcubeio/slim-starter) and [Laravel](https://github.com/blackcubeio/laravel-starter)
starters run it through `blackcube/dboard-bridge`.

## Configuration

The CMS is mounted by `axum-cms` (`src/main.rs`): the database, the files of the contents, the routing of the pages,
the special routes, the cache of the derived images and the CSRF token are the crate's.

```rust
let options = CmsOptions {
    default_locale: Some(DEFAULT_LOCALE.to_owned()),
    excluded_prefixes: vec!["assets/".to_owned()],
    xeo: true,
    md_alternate: true,
    ..CmsOptions::default()
};
```

The handlers are named by their route in `CmsHandlers`, given to `Cms::from_settings` with the options.

## Layout

| Path             | Content                                                              |
|------------------|----------------------------------------------------------------------|
| `src/handlers`   | One handler per type of page, routed by `axum-cms`                   |
| `src/widgets`    | One widget per bloc: it computes its values and renders its template |
| `src/helpers`    | Reading of the blocs, mapping of the elastic schemas to the widgets  |
| `src/layout.rs`  | Head and scripts of the page: SEO tags, built assets                 |
| `src/forms`      | Forms: a model, its rules, its errors in the language of the visitor |
| `src/mail.rs`    | Mails, sent by the API of Mailjet                                    |
| `src/views.rs`   | Helpers and partials of the templates                                |
| `assets/app`     | Front: Aurelia in enhance mode, Tailwind                             |
| `views`          | Sailfish templates: layouts, pages, widgets, partials, mails         |

## Writing a handler

A handler is an axum handler that answers a route of the CMS: the type of a content names the route.

```rust
#[derive(TemplateSimple)]
#[template(path = "landing/index.stpl")]
struct LandingTemplate {
    page: PageView,
}

pub async fn landing(request: PageRequest) -> Result<Html<String>, CmsException> {
    let page = Page::open(request).await?;
    let view = LandingTemplate {
        page: page.render("").await?,
    };

    Ok(Html(view.render_once()?))
}
```

It is named by its route in `src/main.rs`:

```rust
let handlers = CmsHandlers::<Site>::new()
    .page("landing", handlers::landing)
    .error("not-found", 404, handlers::not_found)
    .with_state(site.clone());
```

`CmsHandlers`, `CmsException` and the extractors `PageRequest` is made of (`CmsElement`, `CmsScope`, `CmsLocale`,
`CmsUri`, `CmsXeo`, `CsrfToken`) are the contract of `axum-cms`. `Page` is the example: it opens the page (language,
widgets of the blocs) and gives the template its header, its hero, its blocs, its footer and its layout.

### Error handlers

```rust
let handlers = CmsHandlers::<Site>::new()
    .error("not-found", 404, handlers::not_found)
    .error("server-error", 500..=599, handlers::server_error)
    .with_state(site.clone());
```

An error is handed to the handler that names its code, with the content of the type its route names: an unknown url
is answered by `not_found`. `Option<CmsException>` gives the handler the exception.

## Writing a widget

A widget reads its bloc with `ElasticReader` and gives its values to its template; the markup and its classes are in
the template.

```rust
pub struct Stat {
    pub bloc: ElasticReader,
}

#[derive(TemplateSimple)]
#[template(path = "widgets/stat.stpl")]
struct StatView {
    title: String,
    description: String,
}

impl Stat {
    pub async fn render(&self, _context: &WidgetContext) -> Result<String, CmsException> {
        let view = StatView {
            title: self.bloc.html("title"),
            description: self.bloc.html("description"),
        };

        Ok(view.render_once()?)
    }
}
```

It is then named by its schema in `src/helpers/elastic_to_widget.rs`, and listed in the `Widget` enum of
`src/widgets/mod.rs`.

## Writing a template

The templates are [Sailfish](https://rust-sailfish.github.io/sailfish/) templates. The template of a widget reads the
fields of its view by their name:

```text
<section>
<% if title != "" { %>
    <h<%= level %> class="<%= heading_class(level) %>"><%- title %></h<%= level %>>
<% } %>
<% if let Some(button) = &button { %>
    <a class="cta" href="<%= button.url %>"><%- encode(&button.label) %></a>
<% } %>
</section>
```

- `<%= value %>` is encoded for an attribute; `<%- html %>` is written as it is.
- `encode(text)` encodes a text and keeps its quotes; `attr(name, value)` writes an attribute, nothing without a value;
  `classes(&[…])` joins the classes that are told; `heading_class(level)` gives the classes of a heading.
- `<%+ Partial { … } %>` writes a template of `views/partials`: `Logo`, `FaqItem`, `FeatureLink`, `ContactInput`,
  `ErrorDefault`. A partial is a struct of `src/views.rs` and receives its fields, nothing else.
- A template is compiled with the application: a field it reads and its view has not stops the build.

## Writing a form

A form is a model: its properties carry the rules of [validator](https://crates.io/crates/validator).

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct ContactForm {
    #[validate(custom(function = "not_blank"), email, length(max = 255))]
    pub email: String,
}
```

`Form::load(body)` fills it from a request, `validate()` checks it, `model.contact()` gives what the visitor sent.
The template reads the names, the labels, the error and the attributes `required` and `maxlength` of a field from the
same rules. `validator` tells every rule a value breaks, in no order: the form keeps the first one in the order
`FormModel::RULES` gives. The messages are the keys of the translations of the category `app-validators`, their
placeholders filled by [formatjs_icu_messageformat](https://crates.io/crates/formatjs_icu_messageformat).

## Mails

The mails are sent by the API of Mailjet with [missive](https://crates.io/crates/missive): a mail is three templates
in `views/emails/<locale>`, its subject, its HTML and its text. With `MAILJET_ENABLED=false` they are written in the
log.

## Special routes

Answered by `axum-cms`, no code needed:

| Route | Content-Type | Source |
|---|---|---|
| `/sitemap.xml` | `application/xml` | Active CMS slugs with sitemap metadata |
| `/robots.txt` | `text/plain` | GlobalXeo "Robots" entry |
| `/llms.txt` | `text/plain` | LlmMenu navigation tree |
| `/llms-full.txt` | `text/plain` | LlmMenu tree with full markdown content |
| `/{slug}.md` | `text/markdown` | Markdown export of any CMS page |
| Redirects | 301/302 | Slugs with a target URL |

## Tests

```sh
cargo test
```

The templates are compared with the markup the Eta views of the
[NestJS starter](https://github.com/blackcubeio/nestjs-starter) give for the same values: `tests/golden/*.html`,
written by `node tests/golden/capture.cjs <path of the NestJS starter>`. A reference is never edited to make a test
pass.

## Stack

- [blackcube-dcore](https://github.com/blackcubeio/rust-dcore) — data layer (entities, slugs, SEO)
- [blackcube-ssr](https://github.com/blackcubeio/rust-ssr) — server-side routing and rendering
- [axum-cms](https://github.com/blackcubeio/axum-cms) — the CMS mounted on an axum application

## License

BSD-3-Clause. See [LICENSE.md](LICENSE.md).

## Author

Philippe Gaultier <philippe@blackcube.io>
