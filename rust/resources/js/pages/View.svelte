<script>
    import { Link } from '@inertiajs/svelte';
    import Navbar from '../components/Navbar.svelte';
    import { tick } from 'svelte';

    let embedContainer;
    let renderVersion = 0;
    let diagramStatus = $state('idle');

    $effect(() => {
        item.embedHtml;
        const version = ++renderVersion;
        diagramStatus = 'idle';
        let cancelled = false;

        async function renderDiagrams() {
            await tick();
            const diagrams = embedContainer?.querySelectorAll('pre.mermaid, div.mermaid');
            if (!diagrams?.length) return;

            diagramStatus = 'loading';
            try {
                const { default: mermaid } = await import('mermaid');
                if (cancelled || version !== renderVersion) return;
                mermaid.initialize({ startOnLoad: false, securityLevel: 'strict', layout: 'dagre' });
                await mermaid.run({ nodes: diagrams, suppressErrors: true });
                if (!cancelled && version === renderVersion) diagramStatus = 'idle';
            } catch {
                if (!cancelled && version === renderVersion) diagramStatus = 'error';
            } finally {
                if (!cancelled && version === renderVersion) {
                    diagrams.forEach((node) => (node.dataset.diagramReady = 'true'));
                }
            }
        }

        renderDiagrams();
        return () => { cancelled = true; };
    });

    let { profile, item } = $props();
</script>

<svelte:head>
    <title>{item.title} — {profile.name}</title>
</svelte:head>

<div class="min-h-screen bg-[var(--ds-canvas)] text-[var(--ds-ink)]">
    <Navbar {profile} />

    <main class="mx-auto max-w-[1200px] px-6 py-16 md:py-24">
        <Link href="/" data-pdf-exclude class="inline-flex items-center gap-2 rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-4 py-2.5 text-[14px] font-medium text-[var(--ds-ink)] transition-colors hover:border-[var(--ds-primary)]">
            &lt;- Back to home
        </Link>

        <header class="mt-10">
            <span class="inline-block rounded-full bg-[var(--ds-primary)] px-3 py-1 text-[12px] font-medium tracking-[1.5px] uppercase text-[var(--ds-on-primary)]">{item.category}</span>
        </header>

        <div data-pdf-root>
            <h1 class="font-display mt-5 text-[40px] leading-[1.1] tracking-[-1px] font-normal text-[var(--ds-ink-strong)] sm:text-[52px]">{item.title}</h1>
            <p class="mt-3 text-[18px] leading-[1.55] text-[var(--ds-body)]">{item.subtitle}</p>
            {#if item.company || item.role || item.skills?.length}
                <div class="mt-5 flex flex-wrap gap-3 text-[14px] text-[var(--ds-mute)]">
                    {#if item.company}<span class="rounded-full border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 py-1 text-[var(--ds-ink)]">Company: {item.company}</span>{/if}
                    {#if item.role}<span class="rounded-full border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 py-1 text-[var(--ds-ink)]">Role: {item.role}</span>{/if}
                    {#each item.skills ?? [] as skill}
                        <span class="rounded-full border border-[var(--ds-primary)]/40 bg-[var(--ds-canvas-soft)] px-3 py-1 text-[var(--ds-primary-soft)]">{skill}</span>
                    {/each}
                </div>
            {/if}

            {#if diagramStatus === 'error'}
                <p role="alert" data-pdf-exclude class="mt-10 text-[14px] text-[var(--ds-body)]">Unable to load diagrams.</p>
            {/if}
            <section bind:this={embedContainer} aria-busy={diagramStatus === 'loading'} class="embed-article mt-10 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6 sm:p-8">
                {@html item.embedHtml}
            </section>
        </div>
    </main>
</div>
