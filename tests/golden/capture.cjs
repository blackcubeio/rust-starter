/**
 * Writes the reference markup of the templates: the Eta views of the NestJS starter rendered with fixed values. The
 * tests of the widgets and of the handlers render the same values with the Sailfish templates and compare the two.
 *
 *     node tests/golden/capture.cjs ../../js/nestjs-starter-cms
 *
 * The NestJS starter must be built (`npm run build`): its view engine is read from `dist/`.
 */
const { writeFileSync } = require('node:fs');
const { join, resolve } = require('node:path');

const starterPath = resolve(process.argv[2] ?? '../../js/nestjs-starter-cms');
const { ViewEngine } = require(join(starterPath, 'dist', 'views', 'view-engine.js'));
const viewEngine = new ViewEngine(join(starterPath, 'views'), false);
const description = '<p>Une description.</p>';
const page = {
    htmlLang: 'fr',
    pageTitle: 'Titre & "sous-titre"',
    headTags: ['<meta name="a" content="b">', '<link rel="icon" href="/c">'],
    bodyScripts: ['<script src="/d.js" type="module" defer></script>'],
    header: '<header>en-tête</header>',
    hero: '<section>héros</section>',
    blocs: ['<section>un</section>', '<section>deux</section>'],
    footer: '<footer>pied</footer>',
};
const field = (property, label, required, maxLength, values = {}) => ({
    error: null,
    id: `contactform-${property}`,
    label,
    maxLength,
    name: `ContactForm[${property}]`,
    required,
    value: null,
    ...values,
});
const frames = {
    info: 'border-l-4 border-info-500 bg-info-50 dark:bg-info-900/30 p-6 flex flex-col gap-2',
    warning: 'border-l-4 border-warning-500 bg-warning-50 dark:bg-warning-900/30 p-6 flex flex-col gap-2',
};
const cases = {
    'page': ['page/index', { ...page, sidebar: '<nav>menu</nav>', prevNext: '<nav>suite</nav>' }],
    'page-bare': ['page/index', { ...page, hero: '', blocs: [], sidebar: '', prevNext: '' }],
    'landing': ['landing/index', page],
    'not-found': ['not-found/index', { ...page, hasErrorBloc: false, path: '/fr/absente?a=<b>' }],
    'server-error': ['server-error/index', { ...page, hasErrorBloc: false, timestamp: '2026-12-24 16:36:02 UTC' }],
    'server-error-bloc': ['server-error/index', { ...page, hasErrorBloc: true, timestamp: '2026-12-24 16:36:02 UTC' }],
    'header': ['widgets/header', {
        homeUrl: '/fr',
        navItems: [
            { name: 'À propos & plus', url: '/a-propos' },
            { name: 'L\'aide', url: null },
            { name: 'Contact', url: '/contactez-nous' },
        ],
        translations: [{ label: 'EN', url: '/en' }],
        sidebar: '<nav>menu</nav>',
    }],
    'header-bare': ['widgets/header', { homeUrl: '/', navItems: [], translations: [], sidebar: '' }],
    'footer': ['widgets/footer', { homeUrl: '/fr', navItems: [{ name: 'Mentions & crédits', url: '/mentions' }] }],
    'sidebar': ['widgets/sidebar', {
        title: 'Titre &amp; sous-titre',
        groups: [
            { name: 'Groupe &lt;un&gt;', url: '/fr/groupe', items: [{ name: 'A &amp; B', url: '/fr/groupe/a' }, { name: 'C', url: '/fr/groupe/c' }] },
            { name: 'Sans lien', url: null, items: [] },
        ],
    }],
    'sidebar-bare': ['widgets/sidebar', { title: '', groups: [] }],
    'prev-next': ['widgets/prev-next', { prevUrl: '/fr/avant', prevName: 'Avant & "après"', nextUrl: '/fr/apres', nextName: 'L\'après <suite>' }],
    'prev-next-next': ['widgets/prev-next', { prevUrl: null, prevName: '', nextUrl: '/fr/apres', nextName: 'Après' }],
    'hero': ['widgets/hero', {
        image: '/cache/hero.jpg',
        alt: 'L\'image "une"',
        overline: 'Sur<em>titre</em>',
        title: 'Un <em>titre</em>',
        description,
        primary: { label: 'Commencer <b>ici</b>', url: '/fr/debut?a=1&b=2' },
        secondary: { label: 'L\'autre & la suite', url: '/fr/suite' },
    }],
    'hero-bare': ['widgets/hero', { image: '', alt: '', overline: '', title: '', description: '', primary: null, secondary: null }],
    'section': ['widgets/section', { level: 3, title: 'Un <em>titre</em>' }],
    'section-bare': ['widgets/section', { level: 2, title: '' }],
    'content': ['widgets/content', { position: 'left', image: '/cache/a.jpg', alt: 'L\'image "une"', description }],
    'content-text': ['widgets/content', { position: 'right', image: '', alt: '', description }],
    'content-bare': ['widgets/content', { position: 'right', image: '', alt: '', description: '' }],
    'code': ['widgets/code', { language: 'php', filename: 'src/Index.php', code: '<?php\necho \'a\' . "b" && $x < 3;\n' }],
    'callout': ['widgets/callout', { frameClass: frames.warning, title: 'Attention <em>ici</em>', description }],
    'callout-bare': ['widgets/callout', { frameClass: frames.info, title: '', description: '' }],
    'cta': ['widgets/cta', {
        level: 4,
        title: 'Passez à <br>la suite',
        description,
        button: { label: 'Nous écrire & plus d\'infos', url: 'https://example.com/contact?a=1&b=2' },
    }],
    'cta-bare': ['widgets/cta', { level: 2, title: '', description: '', button: null }],
    'feature': ['widgets/feature', {
        icon: '<svg class="w-5 h-5"></svg>',
        title: 'Rapide',
        description: 'Une <strong>description</strong>',
        link: { label: 'En savoir plus & davantage', url: '/fr/a?b=1&c=2' },
    }],
    'feature-bare': ['widgets/feature', { icon: '', title: '', description: '', link: null }],
    'features': ['widgets/features', {
        cardClass: 'w-full md:w-1/2 lg:w-1/3 px-3 py-3',
        features: [
            { icon: '<svg class="w-5 h-5"></svg>', rank: '01', title: 'A', description: 'a', link: { label: 'En savoir plus', url: '/fr/a' } },
            { icon: '', rank: '02', title: '', description: 'b', link: null },
            { icon: '', rank: '03', title: 'C', description: '', link: null },
        ],
    }],
    'faq': ['widgets/faq', { title: 'Une <em>question</em> ?', description: '<p>Une réponse.</p>' }],
    'faq-bare': ['widgets/faq', { title: 'Sans réponse', description: '' }],
    'faqs': ['widgets/faqs', {
        level: 3,
        title: 'Questions fréquentes',
        description,
        faqs: [
            { title: 'A ?', description: '<p>a</p>' },
            { title: 'B ?', description: '' },
        ],
    }],
    'image': ['widgets/image', { image: '/cache/a.jpg', alt: 'L\'image "une"', placeholder: 'L\'image "une"', caption: '<em>Légende</em>' }],
    'image-bare': ['widgets/image', { image: '', alt: '', placeholder: 'image', caption: '' }],
    'images': ['widgets/images', {
        images: [
            { image: '/cache/a.jpg', alt: 'A & B', placeholder: 'A & B', caption: 'Légende' },
            { image: '', alt: '', placeholder: 'image', caption: '' },
        ],
    }],
    'media-video': ['widgets/media', {
        player: { name: 'youtube', url: 'https://www.youtube.com/embed/abc_-123', height: null },
        playerTitle: 'Un <em>titre</em>',
        hasCaption: true,
        title: 'Un <em>titre</em>',
        description,
    }],
    'media-sound': ['widgets/media', {
        player: { name: 'soundcloud', url: 'https://w.soundcloud.com/player/?url=https%3A%2F%2Fsoundcloud.com%2Fa%2Fb+c&color=%231a66b3&auto_play=false', height: 166 },
        playerTitle: 'soundcloud',
        hasCaption: false,
        title: '',
        description: '',
    }],
    'media-bare': ['widgets/media', { player: null, playerTitle: '', hasCaption: true, title: '', description }],
    'stat': ['widgets/stat', { title: '<strong>42</strong>', description: 'projets livrés' }],
    'stat-bare': ['widgets/stat', { title: '', description: '' }],
    'stats': ['widgets/stats', {
        stats: [
            { title: '42', description: 'projets' },
            { title: '', description: 'sans chiffre' },
        ],
    }],
    'contact': ['widgets/contact', {
        formLabel: 'Formulaire',
        description,
        csrfParameter: '_csrf',
        csrfToken: 'jeton',
        name: field('name', 'Nom', true, 255, { error: 'Le nom ne peut pas être vide & l\'erreur.' }),
        email: field('email', 'Email', true, 255, { value: 'jean@example.com' }),
        company: field('company', 'Société', false, 255, { value: 'Acme & <Fils> "SA"' }),
        message: field('message', 'Message', true, 65535, { value: 'Bonjour, c\'est <un> test & rien d\'autre' }),
        messagePlaceholder: 'Votre message…',
        sendLabel: 'Envoyer',
    }],
    'contact-sent': ['widgets/contact-sent', { label: 'Envoyé', title: 'Merci <em>beaucoup</em>', description: '<p>Nous revenons vers vous.</p>' }],
    'contact-sent-bare': ['widgets/contact-sent', { label: 'Sent', title: '', description: '' }],
    'error': ['widgets/error', {
        httpCode: 500,
        label: 'Erreur interne',
        description,
        path: '/fr/page?a=<b>&c="d"',
        urlLabel: 'URL :',
        causes: [{ code: '', name: 'CmsException', message: 'Essai de <panne>', stack: '' }],
        homeLabel: 'Retour à l\'accueil →',
    }],
    'error-bare': ['widgets/error', { httpCode: null, label: 'Erreur', description: '', path: '', urlLabel: 'URL :', causes: [], homeLabel: 'Retour à l\'accueil →' }],
};

for (const [name, [view, values]] of Object.entries(cases)) {
    writeFileSync(join(__dirname, `${name}.html`), viewEngine.render(view, values));
}
console.log(`${Object.keys(cases).length} reference files written`);
