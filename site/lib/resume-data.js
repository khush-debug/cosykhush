// Structured résumé data for Khush XP (the on-screen CV and the About Me window).
// Kept in step with the master CV (~/skill/cv/Kshitiz_Mittal_CV.tex). Only facts Kshitiz has given or published.
// Deliberately excluded: phone number, any visa / immigration information.
// Email and LinkedIn are NOT stored here: apps read them from ctx.site settings
// (contactEmail, linkedin) so the admin panel stays the single source for contact details.

export const resume = {
  name: 'Kshitiz Mittal',
  nickname: 'Khush',
  tagline: 'PR & Communications | Content & Social Media | Brand Storytelling',
  location: 'Dundalk, Co. Louth, Ireland',

  summary:
    "PR and content graduate (BA Hons Digital Marketing and Public Relations, DkIT) and full-time Vice President for " +
    "Student Engagement at DkIT Students' Union, representing 7,000 students. Sold 1,000 Freshers' Week tickets across " +
    'four venues and raised student engagement 22% since July 2026. Plans the campaign, writes the copy, then shoots, ' +
    'edits and colour grades the video.',

  // the numbers a reader should leave with (a strip under the summary)
  stats: [
    { n: '7,000', l: 'students represented' },
    { n: '1,000', l: "Freshers' Week tickets sold" },
    { n: '+22%', l: 'student engagement since July 2026' },
    { n: '600', l: 'Christmas party tickets on day one' },
  ],

  experience: [
    {
      title: 'Vice President for Student Engagement',
      org: "DkIT Students' Union",
      location: 'Dundalk, Ireland',
      dates: 'Jul 2026 - Present',
      note: 'Full-time. Previously International Officer (part-time), Sep 2025 - Jun 2026.',
      bullets: [
        'Lead student engagement for 7,000 students as DkIT moves towards university status; engagement is up 22% since July 2026.',
        "Ran Freshers' Week across four venues on four dates and sold 1,000 tickets, from week passes to single-event tickets.",
        'Sold 600 tickets on the first day of sales for the Christmas party and organised the DkIT Christmas Market with 30 vendors.',
        'Planned and ran Destress, the pre-exam stress campaign, and No Means No, a consent campaign on sexual health and gender-based violence.',
        "Shot and edited videos for DkIT Pastoral Care, the Health Unit and the mental health service, and produce the Students' Union's social content.",
        "Sit on the institute's governing body and represent DkIT at AMLÉ, the national students' union.",
      ],
    },
    {
      title: 'Marketing and Student Incubation Intern',
      org: 'Regional Development Centre, DkIT',
      location: 'Dundalk, Ireland',
      dates: 'Jan 2025 - Aug 2025',
      note: 'Eight-month third-year placement.',
      bullets: [
        "Helped organise DkIT's student incubation programme and launched its marketing, interviewing 25+ student applicants.",
        'Worked with five student businesses through a 12-week incubation phase and brought the teams to Cork; two went on to place in the national top seven.',
      ],
    },
    {
      title: 'Student Researcher',
      org: 'N-TUTORR',
      location: 'Dundalk, Ireland',
      dates: 'Jun 2024 - Dec 2024',
      bullets: [
        'Researched the digital transformation of teaching and learning through surveys and case studies, and presented the findings to a national panel in Dublin.',
      ],
    },
  ],

  ventures: [
    {
      title: 'Former Co-Founder',
      org: 'Sharpz Studio',
      location: 'Crossmaglen and Dundalk',
      dates: 'Jan 2025 - Oct 2026',
      bullets: [
        'Doubled bookings across two barbershops and raised the repeat-customer rate.',
        "Positioned the brand around men's mental health and ran community events to build its local profile.",
        "Shot and edited the studio's photo and video content, and hired outside creators to scale its social output.",
      ],
    },
    {
      title: 'Former Co-Founder',
      org: 'Canopy Coffee',
      location: 'Newry, Northern Ireland',
      dates: 'Jul 2026 - Oct 2026',
      bullets: [
        'Launched a roadside coffee trailer brand; average daily sales rose 48% from August to September 2026.',
        'Pitched a Newry influencer agency and scoped a gifted collaboration with 5-10 local food and drink creators.',
        "Automated daily sales reports from till data to the team's WhatsApp group, showing peak and dead hours.",
      ],
    },
  ],

  projects: [
    {
      title: 'Ribbon Runway PR Campaign',
      org: 'Breastcare by Alison',
      location: 'Dundalk, Ireland',
      dates: 'Mar 2024 - May 2024',
      bullets: ['Wrote the press releases and promotional material, and planned ticket sales for the Ribbon Runway event.'],
    },
    {
      title: 'SEO and Content',
      org: 'Visit Things to Do',
      location: 'Ireland',
      dates: 'May 2024 - Nov 2024',
      bullets: ['Moved the site from page three to page one of Google through on-page SEO and keyword work; produced drone footage and ran lead generation.'],
    },
    {
      title: 'Campaign Intern',
      org: 'Muchgrange Farm',
      location: 'Greenore, Co. Louth',
      dates: 'Feb 2026 - May 2026',
      bullets: ["Campaign content and photography for the farm's open day."],
    },
    {
      title: 'Freelance Photographer and Videographer',
      org: 'LéFotugrapher',
      location: 'Ireland',
      dates: '2013 - Present',
      bullets: ['Event and brand shoots, including the JP Morgan x DkIT Business Society session, a Belfast barber conference, the DkIT 10K and Park Street Bistro.'],
    },
  ],

  // older roles, one line each
  earlier: [
    'Content Creator and Drone Pilot, Eco Energy Improvements (Feb 2023 - Oct 2023)',
    'Marketing Communications Consultant, Mini India, Dublin (Feb 2023 - Oct 2023)',
  ],

  education: [
    {
      title: 'BA (Hons) Digital Marketing and Public Relations',
      org: 'Dundalk Institute of Technology (DkIT)',
      location: 'Dundalk, Ireland',
      dates: 'Sep 2022 - Oct 2026',
      note: 'Second Class Honours (69%) at Level 8; First Class Honours (77%) at Level 7.',
    },
    {
      title: 'Senior Secondary Certificate (CBSE Class XII)',
      org: 'Kendriya Vidyalaya Dirang',
      location: 'Arunachal Pradesh, India',
      dates: 'May 2021',
    },
  ],

  skills: [
    { label: 'PR and campaigns', items: ['press releases', 'media relations', 'campaign planning', 'event PR and ticketed events', 'influencer outreach', 'stakeholder engagement'] },
    { label: 'Content and video', items: ['short-form video (Reels, TikTok)', 'filming and editing', 'colour grading in DaVinci Resolve', 'photography', 'drone filming', 'poster and carousel design'] },
    { label: 'Digital and social', items: ['Meta Ads Manager', 'LinkedIn Ads', 'on-page SEO', 'Google Analytics', 'Google Search Console', 'Google Business Profile', 'Mailchimp'] },
    { label: 'AI and automation', items: ['prompt design', 'AI-assisted content workflows', 'automated reporting', 'web tools built with AI coding agents (this site included)'] },
    { label: 'Tools and languages', items: ['DaVinci Resolve', 'Adobe Creative Suite', 'Procreate', 'Notion', 'English', 'Hindi'] },
  ],
  // kept for older callers
  tools: ['DaVinci Resolve (colour grading)', 'Adobe Creative Suite', 'Meta Ads Manager', 'LinkedIn Ads', 'Google Analytics', 'Google Search Console', 'Mailchimp', 'Notion', 'Procreate'],
  languages: ['English', 'Hindi'],
  interests: [],

  // Short, CV-backed highlight cards (About Me window)
  highlights: [
    { key: 'su', title: "Vice President, DkIT Students' Union", text: "Leads engagement for 7,000 students. Sold 1,000 Freshers' Week tickets; engagement up 22% since July 2026." },
    { key: 'canopy', title: 'Former co-founder, Canopy Coffee', text: 'Roadside coffee trailer in Newry. Average daily sales up 48% from August to September 2026.' },
    { key: 'sharpz', title: 'Former co-founder, Sharpz Studio', text: 'Doubled bookings across two barbershops and grew the repeat-customer rate.' },
    { key: 'research', title: 'Presented to a national panel', text: 'N-TUTORR student researcher on the digital transformation of teaching, presented in Dublin.' },
  ],

  // Chips for the About Me window (all from the CV skills section)
  chips: ['Press releases', 'Media relations', 'Campaign planning', 'Event PR', 'Ticketed events', 'Influencer outreach', 'Short-form video', 'Video editing', 'Colour grading', 'Photography', 'Drone filming', 'On-page SEO', 'Paid social', 'DaVinci Resolve', 'Adobe Creative Suite', 'Meta Ads Manager'],
};

export default resume;
