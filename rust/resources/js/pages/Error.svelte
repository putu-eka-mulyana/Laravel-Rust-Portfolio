<script>
    let { status = 500, message = 'Something went wrong', error } = $props();
    let code = $derived(error?.status ?? status);
    let detail = $derived(error?.message ?? message);
</script>

<svelte:head>
    <title>{code} — Portfolio</title>
</svelte:head>

<main class="flex min-h-screen flex-col items-center justify-center bg-[var(--ds-canvas)] px-6 py-16 text-[var(--ds-ink)]">
    <p class="text-[13px] font-medium tracking-[1.5px] uppercase text-[var(--ds-primary-soft)]">Error</p>
    <h1 class="font-display mt-4 text-[64px] leading-none text-[var(--ds-ink-strong)]">{code}</h1>
    <p class="mt-4 max-w-md text-center text-[16px] text-[var(--ds-body)]">{detail}</p>
    <a href="/" class="mt-8 rounded-[6px] border border-[var(--ds-hairline)] px-4 py-2.5 text-[14px] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]">
        Back to home
    </a>
</main>
