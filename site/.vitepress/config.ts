import { defineConfig } from 'vitepress'

// Keyternity's user documentation, published at https://keyternity.heavymeta.art
// (public/CNAME). The app links to pages here by path (src/lib.rs DOCS_URL), so
// don't rename a page without updating the app.
export default defineConfig({
  title: 'Keyternity',
  description: 'User guide for Keyternity, a 2D skeletal animator built for artists.',
  lang: 'en',
  cleanUrls: true,
  lastUpdated: true,
  head: [['link', { rel: 'icon', href: '/favicon.ico' }]],

  themeConfig: {
    logo: '/logo.png',
    search: { provider: 'local' },
    outline: [2, 3],

    nav: [
      { text: 'Starter guide', link: '/guide/starter-guide' },
      { text: 'Download', link: 'https://github.com/inviti8/keyternity/releases/latest' },
      { text: 'Support', link: '/more/support' }
    ],

    sidebar: [
      {
        text: 'Getting started',
        items: [
          { text: 'Install', link: '/guide/install' },
          { text: 'Starter guide', link: '/guide/starter-guide' },
          { text: 'The interface', link: '/guide/interface' }
        ]
      },
      {
        text: 'Rigging',
        items: [
          { text: 'Bones', link: '/rigging/bones' },
          { text: 'Textures and styles', link: '/rigging/textures-and-styles' },
          { text: 'Photoshop import', link: '/rigging/psd-import' },
          { text: 'Meshes', link: '/rigging/meshes' },
          { text: 'Skinning', link: '/rigging/skinning' },
          { text: 'Inverse kinematics', link: '/rigging/ik' },
          { text: 'Physics', link: '/rigging/physics' }
        ]
      },
      {
        text: 'Animating',
        items: [
          { text: 'Keyframes', link: '/animation/keyframes' },
          { text: 'Timeline and layers', link: '/animation/timeline-and-layers' },
          { text: 'Motion paths', link: '/animation/motion-paths' },
          { text: 'Shapes and the face rig', link: '/animation/shapes-and-face-rig' },
          { text: 'Audio and lip sync', link: '/animation/audio-and-lip-sync' },
          { text: 'Voices', link: '/animation/voices' }
        ]
      },
      {
        text: 'Import and export',
        items: [
          { text: 'Exporting', link: '/export/export' },
          { text: 'Frame sequences', link: '/animation/frame-sequences' },
          { text: 'DragonBones', link: '/export/dragonbones' },
          { text: 'glTF', link: '/export/gltf' }
        ]
      },
      {
        text: 'More',
        items: [
          { text: 'AI agent', link: '/more/ai-agent' },
          { text: 'Settings and shortcuts', link: '/more/settings-and-shortcuts' },
          { text: 'Keyternity and SkelForm', link: '/more/skelform' },
          { text: 'Support', link: '/more/support' }
        ]
      }
    ],

    socialLinks: [{ icon: 'github', link: 'https://github.com/inviti8/keyternity' }],
    footer: {
      message: 'Keyternity is free software under the GPL-3.0 license.',
      copyright: 'HEAVYMETA'
    }
  }
})
