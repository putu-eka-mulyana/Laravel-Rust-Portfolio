<script>
    import { Link } from '@inertiajs/svelte';
    import Navbar from '../components/Navbar.svelte';

    let { profile, skills, portfolios } = $props();

    function companyUrl(item, index) {
        if (item.slug) {
            return `/company/${encodeURIComponent(item.slug)}?entry=${index}`;
        }

        const slug = (item.company ?? '')
            .toLowerCase()
            .trim()
            .replace(/[^a-z0-9]+/g, '-')
            .replace(/^-+|-+$/g, '');

        return `/company/${encodeURIComponent(slug)}?entry=${index}`;
    }

    let skillLinks = $derived(
        new Map(
            [...skills.used_at_work, ...skills.unused]
                .filter((s) => s.hasLink && s.slug)
                .map((s) => [s.name.toLowerCase(), s.slug]),
        ),
    );
</script>

<svelte:head>
    <title>{profile.name} — {profile.role}</title>
</svelte:head>

<div class="portfolio-page">
    <Navbar {profile} />

    <main class="portfolio-main">
        <section class="hero">
            <div class="hero-copy">
                <h1>{profile.name}</h1>
                <p class="hero-motto">{profile.motto}</p>
                <a class="hero-link" href="#pengalaman">Explore experience <span aria-hidden="true">↓</span></a>
            </div>
            <div class="hero-portrait">
                <img src={profile.photo} alt={profile.name} />
                <svg class="hero-portrait-frame" viewBox="0 0 360 360" aria-hidden="true">
                    <defs>
                        <path id="portrait-caption-arc" d="M 28.6 250.6 A 167 167 0 0 0 331.4 250.6" />
                    </defs>
                    <path d="M 33 243.1 A 160 160 0 0 0 327 243.1" fill="none" stroke="rgb(0 217 146 / 0.45)" stroke-width="32" />
                    <text fill="#fff" font-size="20" font-weight="700" letter-spacing="1">
                        <textPath href="#portrait-caption-arc" startOffset="50%" text-anchor="middle">{profile.role}</textPath>
                    </text>
                </svg>
            </div>
        </section>

        <section class="portfolio-section" id="keahlian">
            <div class="section-heading">
                <h2>Skills</h2>
            </div>
            <div class="skill-groups">
                {#each [{ title: 'Used at Work', description: 'Technologies used in professional projects.', items: skills.used_at_work }, { title: 'Explored Independently', description: 'Technologies I explore outside my primary work.', items: skills.unused }] as group}
                    <div class="skill-group">
                        <h3>{group.title}</h3>
                        <p>{group.description}</p>
                        <div class="skill-list">
                            {#each group.items as skill, index}
                                {#if skill.hasLink && skill.slug}
                                    <Link href={`/view/${skill.slug}`} class="skill-chip skill-chip-link">
                                        <svg class="skill-lamp" style={`--skill-delay: ${index * 350}ms`} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M9 21c0 .55.45 1 1 1h4c.55 0 1-.45 1-1v-1H9v1zm3-19C8.14 2 5 5.14 5 9c0 2.38 1.19 4.47 3 5.74V17c0 .55.45 1 1 1h6c.55 0 1-.45 1-1v-2.26c1.81-1.27 3-3.36 3-5.74 0-3.86-3.14-7-7-7z" /></svg>
                                        {skill.name}
                                    </Link>
                                {:else}
                                    <span class="skill-chip">{skill.name}</span>
                                {/if}
                            {/each}
                        </div>
                    </div>
                {/each}
            </div>
        </section>

        <section class="portfolio-section experience-section" id="pengalaman">
            <div class="section-heading">
                <h2>Portfolio &amp; Experience</h2>
            </div>
            <div class="experience-list">
                {#each portfolios as item, index}
                    <article class="experience-item">
                        <div class="experience-meta">
                            <Link href={companyUrl(item, index)} class="hover:underline"><strong>{item.company}</strong></Link>
                            <span>{item.period}</span>
                        </div>
                        <div class="experience-content">
                            <h3><Link href={companyUrl(item, index)} class="hover:underline">{item.role}</Link></h3>
                            <p>{item.summary}</p>
                            <div class="experience-tags">
                                {#each item.skills ?? [] as tag}
                                    {@const matchedSlug = skillLinks.get(tag.toLowerCase())}
                                    {#if matchedSlug}
                                        <Link href={`/view/${matchedSlug}`} class="hover:underline">{tag}</Link>
                                    {:else}
                                        <span>{tag}</span>
                                    {/if}
                                {/each}
                            </div>
                            {#if item.slug}
                                <Link href={companyUrl(item, index)} class="experience-link">View details <span aria-hidden="true">↗</span></Link>
                            {/if}
                        </div>
                    </article>
                {/each}
            </div>
        </section>
        {#if profile.educationInstitution}
            <section class="portfolio-section education-section" id="education">
                <div class="section-heading">
                    <h2>Education</h2>
                </div>
                <article class="education-card">
                    <svg class="education-icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 3 1 9l11 6 9-4.91V17h2V9L12 3Zm-6 10.18v4L12 21l6-3.82v-4L12 16l-6-2.82Z" /></svg>
                    <div class="education-body">
                        {#if profile.educationDegree}<h3>{profile.educationDegree}</h3>{/if}
                        <p class="education-school">{profile.educationInstitution}</p>
                        {#if profile.educationPeriod}<span class="education-period">{profile.educationPeriod}</span>{/if}
                    </div>
                </article>
            </section>
        {/if}
    </main>

    <footer class="portfolio-footer">
        <div>
            <div class="footer-identity">
                <div class="footer-name-row">
                    <span class="text-[14px] font-medium tracking-tight text-[var(--ds-ink-strong)]">{profile.name}</span>
                    {#if profile.linkedinUrl}
                        <a href={profile.linkedinUrl} target="_blank" rel="noreferrer" aria-label="Open LinkedIn profile" title="LinkedIn">
                            <svg aria-hidden="true" viewBox="0 0 24 24" fill="currentColor"><path d="M6.5 8.5A1.5 1.5 0 1 0 6.5 5.5a1.5 1.5 0 0 0 0 3ZM5 9.75h3v9.25H5V9.75Zm5 0h2.87v1.26h.04c.4-.76 1.37-1.56 2.82-1.56 3.02 0 3.58 1.99 3.58 4.58V19h-3v-4.4c0-1.05-.02-2.4-1.47-2.4-1.47 0-1.69 1.15-1.69 2.32V19h-3V9.75Z" /></svg>
                        </a>
                    {/if}
                </div>
                <span class="footer-role">{profile.role}</span>
            </div>
        </div>
    </footer>
</div>
