<script>
    import { Link, router, page } from '@inertiajs/svelte';

    let { profile } = $props();
    let email = $state('');
    let password = $state('');
    let submitting = $state(false);

    function handleSubmit(event) {
        event.preventDefault();
        submitting = true;
        router.post(
            '/admin/login',
            { email, password },
            {
                onFinish: () => {
                    submitting = false;
                },
            },
        );
    }
</script>

<svelte:head>
    <title>Admin Login — {profile.name}</title>
</svelte:head>

<main class="flex min-h-screen items-center justify-center bg-[var(--ds-canvas)] px-6 py-16 text-[var(--ds-ink)]">
    <div class="w-full max-w-md rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-8">
        <span class="inline-block rounded-full bg-[var(--ds-primary)] px-3 py-1 text-[12px] font-medium tracking-[1.5px] uppercase text-[var(--ds-on-primary)]">Admin</span>
        <h1 class="font-display mt-5 text-[36px] leading-[1.15] tracking-[-0.5px] font-normal text-[var(--ds-ink-strong)]">Admin Login</h1>

        <form class="mt-6 space-y-4" onsubmit={handleSubmit}>
            <div>
                <label for="admin-email" class="block text-[13px] font-medium text-[var(--ds-ink)]">Email</label>
                <input id="admin-email" type="email" bind:value={email} required placeholder="admin@casper.dev" class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[15px] text-[var(--ds-ink)] outline-none focus:border-[var(--ds-primary)]" />
            </div>
            <div>
                <label for="admin-password" class="block text-[13px] font-medium text-[var(--ds-ink)]">Password</label>
                <input id="admin-password" type="password" bind:value={password} required placeholder="••••••••" class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[15px] text-[var(--ds-ink)] outline-none focus:border-[var(--ds-primary)]" />
            </div>
            {#if page.props.errors?.email}
                <p class="rounded-[8px] border border-[var(--ds-primary)]/40 bg-[var(--ds-canvas)] p-3 text-[13px] text-red-500">{page.props.errors.email}</p>
            {/if}
            <button type="submit" disabled={submitting} class="w-full cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-4 py-3 text-[14px] font-medium leading-none text-[var(--ds-on-primary)] transition-opacity hover:opacity-90 disabled:opacity-60">
                {submitting ? 'Signing in...' : 'Sign in'}
            </button>
        </form>

        <div class="mt-6 border-t border-[var(--ds-hairline)] pt-4 text-center">
            <Link href="/" class="text-[14px] text-[var(--ds-primary-soft)] hover:underline">&lt;- Back to home</Link>
        </div>
    </div>
</main>
