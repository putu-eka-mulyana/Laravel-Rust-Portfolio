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
                            {#each group.items as skill}
                                {#if skill.hasLink && skill.slug}
                                    <Link href={`/view/${skill.slug}`} class="skill-chip skill-chip-link">
                                        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M9 21c0 .55.45 1 1 1h4c.55 0 1-.45 1-1v-1H9v1zm3-19C8.14 2 5 5.14 5 9c0 2.38 1.19 4.47 3 5.74V17c0 .55.45 1 1 1h6c.55 0 1-.45 1-1v-2.26c1.81-1.27 3-3.36 3-5.74 0-3.86-3.14-7-7-7z" /></svg>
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
    </main>

    <footer class="portfolio-footer">
        <div><span>{profile.name}</span></div>
    </footer>
</div>
