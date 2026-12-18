// Structured résumé data for Khush XP (the on-screen CV and the About Me window).
// Email and external links are read from ctx.site settings so the admin panel stays the single source for contact details.

export const resume = {
  name: 'Khushman Singh Gill',
  nickname: 'Khush',
  tagline: 'Frontend Developer | UI/UX Designer | Brand Strategist | Graphic Designer',
  location: 'Punjab, India',

  summary:
    'I’m a designer and frontend developer based in Punjab, India. I build websites, portfolios, and brand ' +
    'identities for creators and small businesses—combining user-centered UI/UX design, modern frontend ' +
    'engineering, graphic design, and brand strategy.',

  // the numbers / pillars a reader should leave with (a strip under the summary)
  stats: [
    { n: '4+', l: 'shipped web platforms & brands' },
    { n: '5', l: 'core design & dev disciplines' },
    { n: 'UI/UX', l: 'Figma, design systems & prototyping' },
    { n: 'Code', l: 'Next.js, React, Tailwind & Three.js' },
  ],

  experience: [
    {
      title: 'Frontend Developer & UI/UX Designer',
      org: 'Independent Studio (khushgill.vercel.app)',
      location: 'Punjab, India · Global Scope',
      dates: 'Present',
      note: 'Websites, graphics & brand identities for businesses and creators.',
      bullets: [
        'Design clear user journeys, intuitive interfaces, and scalable design systems in Figma.',
        'Build high-performance, responsive websites with Next.js, React, Tailwind CSS, Three.js, and subtle interactive motion.',
        'Create marketing collateral, social media kits, posters, and brand guidelines from concept to launch.',
      ],
    },
  ],

  ventures: [],

  projects: [
    {
      title: 'Supreme Infosys — Commercial Web Platform',
      org: 'lallycomputers.vercel.app',
      location: 'E-Commerce · Hardware Retail',
      dates: '2026',
      bullets: [
        'Transformed an enterprise hardware catalog into a high-conversion digital storefront with organized product categories, clear specs, and responsive multi-device UI using Next.js, React, and Tailwind CSS.',
      ],
    },
    {
      title: 'Slyphe — Brand & Visual Design',
      org: 'slyphe.vercel.app',
      location: 'Brand Identity · Editorial Experience',
      dates: '2026',
      bullets: [
        'Crafted visual style, brand voice, design tokens (typography & color palette), and online strategy for a luxury storefront.',
      ],
    },
    {
      title: 'Mikey CCM — Creator Portfolio',
      org: 'mikeyccm.vercel.app',
      location: 'Web Design · Creator Portfolio',
      dates: '2026',
      bullets: [
        'Designed and built a portfolio for a Roblox creator manager featuring a filterable game roster and direct contact flow.',
      ],
    },
    {
      title: 'Personal Portfolio (Khushman Gill)',
      org: 'khushgill.vercel.app',
      location: 'Design & Code',
      dates: '2026',
      bullets: [
        'Built an editorial showcase featuring interactive case studies, custom motion, and a Rust/WebAssembly frontend.',
      ],
    },
  ],

  earlier: [],

  education: [],

  skills: [
    { label: 'UI/UX & Experience Design', items: ['Website Design', 'UX Strategy', 'Design Systems', 'Figma', 'User Journeys'] },
    { label: 'Frontend Engineering', items: ['Next.js & React', 'Responsive UI', 'Tailwind CSS', 'Three.js', 'Interactive Motion', 'Rust / WebAssembly'] },
    { label: 'Graphic Design', items: ['Digital Art', 'Marketing Collateral', 'Posters & Print', 'Social Media Kits', 'Visual Hierarchy'] },
    { label: 'Brand Strategy', items: ['Visual Identity', 'Typography', 'Color Systems', 'Brand Guidelines', 'Idea to Launch'] },
    { label: 'Tools', items: ['Figma', 'Adobe Photoshop', 'Adobe Illustrator', 'Vercel', 'GitHub'] },
  ],
  // kept for older callers
  tools: ['Figma', 'Adobe Photoshop', 'Adobe Illustrator', 'Next.js', 'React', 'Tailwind CSS', 'Three.js', 'Vercel'],
  languages: ['English', 'Punjabi', 'Hindi'],
  interests: [],

  // Short highlight cards (About Me window)
  highlights: [
    { key: 'supreme', title: 'Supreme Infosys', text: 'Enterprise hardware catalog transformed into a responsive Next.js & Tailwind digital storefront.' },
    { key: 'slyphe', title: 'Slyphe Brand Identity', text: 'Editorial luxury storefront identity, typography, color tokens, and web strategy.' },
    { key: 'mikey', title: 'Mikey CCM', text: 'Creator manager portfolio with a filterable game roster and responsive mobile design.' },
    { key: 'approach', title: 'Understand → Deliver', text: 'Direct 1-on-1 collaboration from discovery and planning through testing and clean handover.' },
  ],

  // Chips for the About Me window
  chips: ['Frontend Development', 'UI/UX Design', 'Brand Strategy', 'Graphic Design', 'Next.js', 'React', 'Tailwind CSS', 'Three.js', 'Figma', 'Photoshop', 'Illustrator', 'Design Systems'],
};

export default resume;
