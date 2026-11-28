const tools = [
  {
    title: 'Paint the world',
    text: 'Raise mountain ranges, paint biomes and place forests with brushes that feel familiar to WorldPainter users.',
    route: '/guide/brushes/',
    link: 'Explore the brushes',
  },
  {
    title: 'Generate the terrain',
    text: 'Connect nodes to build mountain ranges, erode valleys and lay out rivers. Preview the terrain before applying it to your map.',
    route: '/guide/terrain-graphs/',
    link: 'Explore terrain graphs',
  },
  {
    title: 'Sculpt in 3D',
    text: 'Carve caves, build arches and shape floating islands, then walk through the result at player height.',
    route: '/guide/3d-sculpt/',
    link: 'Explore 3D Sculpt',
  },
];

export function home({ url, esc, REPO, latest }) {
  const warm = latest && Number(latest.version.split('.')[0]) >= 2;
  return `
<section class="hero" aria-labelledby="hero-title">
  <div class="launch${warm ? ' launch-warm' : ''}">
    <div class="launch-bg" aria-hidden="true"><i class="wash"></i><i class="stripes"></i><i class="dots-a"></i><i class="dots-b"></i><i class="block"></i><i class="dots-c"></i><i class="dots-d"></i><i class="dots-e"></i></div>
    <div class="hero-stage">
    <div class="hero-copy">
      <p class="eyebrow"><span class="edition-mark" aria-hidden="true"></span> Minecraft Java Edition</p>
      <h1 id="hero-title">Shape entire<br> <em>worlds.</em></h1>
      <p class="hero-lede">Massif is the open-source map editor for Minecraft. Paint vast landscapes, design terrain with nodes, and sculpt the world in 3D.</p>
      <div class="cta">
        <a class="pill pill-solid big" href="${url('/download/')}">Download Massif</a>
        <a class="pill pill-ghost big" href="${REPO}">View on GitHub</a>
      </div>
      <p class="fine">Free for Windows, macOS and Linux</p>
    </div>
    <div class="release-banner">
      <p class="eyebrow">${latest ? 'Latest stable release' : 'Release notes'}</p>
      <h2>Massif${latest ? ` <strong>${esc(latest.version)}</strong>` : ''}</h2>
      <a class="text-link" href="${url(latest?.route || '/whats-new/')}">Read the changelog</a>
    </div>
    </div>
  </div>
  <div class="hero-facts">
    <div><span>Open source</span><strong>GPL-3.0-or-later</strong></div>
    <div><span>WorldPainter import</span><strong>Open .world files</strong></div>
    <div><span>Built for large maps</span><strong>Tens of thousands of blocks wide</strong></div>
    <div><span>Minecraft export</span><strong>Java Edition saves</strong></div>
  </div>
</section>

<section class="section" id="features" aria-labelledby="features-title">
  <header class="section-head row">
    <div><p class="eyebrow">The editor</p><h2 id="features-title">From the map<br> to every block.</h2></div>
    <p class="lede">Generate a base map, refine it by hand, then walk through it at player height.</p>
  </header>
  <div class="feature-grid">
    ${tools.map((tool) => `<article class="feature">
      <div class="feature-text">
        <h3>${tool.title}</h3>
        <p>${tool.text}</p>
        <a class="text-link" href="${url(tool.route)}">${tool.link}</a>
      </div>
    </article>`).join('')}
  </div>
</section>

<section class="section" aria-labelledby="start-title">
  <div class="start">
    <div>
      <p class="eyebrow">Get started</p>
      <h2 id="start-title">Bring your next map to life.</h2>
      <p>Start with a blank world, a terrain template, or a map you already built in WorldPainter.</p>
    </div>
    <div class="start-actions">
      <a class="pill pill-solid big" href="${url('/download/')}">Download Massif${latest ? ' ' + esc(latest.version) : ''}</a>
      <a class="text-link" href="${url('/guide/')}">Read the guide</a>
    </div>
  </div>
</section>`;
}
