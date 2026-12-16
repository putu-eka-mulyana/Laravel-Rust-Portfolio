<script>
    import { Link } from '@inertiajs/svelte';
    import { flushSync, onMount } from 'svelte';

    let { profile } = $props();
    let isLight = $state(false);
    let downloadingPdf = $state(false);
    let menuOpen = $state(false);
    let menuButton;
    let themeTransition;
    let hireButton;
    let flyingButton;
    let isFlying = $state(false);
    let pointer = null;
    let flightPaused = false;

    function startFlight() {
        const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
        let frame;
        let start;
        let origin;
        let facingRight = false;
        let lastFrame;
        let targetX;
        let targetY;
        let directionAnchor;
        let flightX;
        let flightY;

        function movePointer(event) {
            if (event.pointerType === 'mouse' || event.pointerType === 'pen') {
                pointer = { x: event.clientX, y: event.clientY };
            }
        }

        function animate(time) {
            if (motion.matches || document.hidden) {
                isFlying = false;
                start = undefined;
                lastFrame = undefined;
                flightPaused = false;
                flightX = undefined;
                flightY = undefined;
                frame = requestAnimationFrame(animate);
                return;
            }
            const elapsed = lastFrame === undefined ? 16 : Math.min(time - lastFrame, 64);
            lastFrame = time;
            if (flightPaused) {
                if (start !== undefined) start += elapsed;
                frame = requestAnimationFrame(animate);
                return;
            }
            if (start === undefined) {
                start = time;
                origin = hireButton.getBoundingClientRect();
                directionAnchor = origin.left;
                targetX = pointer?.x ?? origin.left + origin.width / 2 - 80;
                targetY = pointer?.y ?? origin.bottom + 80;
                flightX = origin.left;
                flightY = origin.top;
            }
            const progress = (time - start) / 8750;
            if (time - start >= 11000) {
                isFlying = false;
                flightX = undefined;
                flightY = undefined;
                start = undefined;
                frame = requestAnimationFrame(animate);
                return;
            }
            const active = progress < 0.8;
            isFlying = active;
            if (active) {
                const target = pointer ?? { x: origin.left + origin.width / 2 - 80, y: origin.bottom + 80 };
                const smoothing = 1 - Math.exp(-elapsed / 350);
                targetX += (target.x - targetX) * smoothing;
                targetY += (target.y - targetY) * smoothing;
                const radius = 200;
                const angle = Math.PI * 2 * Math.max(0, Math.min(1, (progress - 0.2) / 0.4));
                const phase = Math.min(1, (time - start) / 1000, (7000 - (time - start)) / 1000);
                const blend = Math.max(0, phase) ** 2 * (3 - 2 * Math.max(0, phase));
                const desiredX = origin.left + (targetX + Math.cos(angle) * radius - origin.width / 2 - origin.left) * blend;
                const desiredY = origin.top + (targetY + Math.sin(angle) * radius - origin.height / 2 - origin.top) * blend;
                const remaining = 7000 - (time - start);
                const movement = 1 - Math.exp(-elapsed / Math.max(10, Math.min(180, remaining / 4)));
                const x = flightX === undefined ? desiredX : flightX + (desiredX - flightX) * movement;
                const y = flightY === undefined ? desiredY : flightY + (desiredY - flightY) * movement;
                const nearPointer = (left, top) => pointer
                    && pointer.x >= left - 140 && pointer.x <= left + origin.width + 140
                    && pointer.y >= top - 65 && pointer.y <= top + origin.height + 65;
                if (flightX !== undefined && (nearPointer(flightX, flightY) || nearPointer(x, y))) {
                    frame = requestAnimationFrame(animate);
                    return;
                }
                flightX = x;
                flightY = y;
                if (Math.abs(x - directionAnchor) > 14) {
                    facingRight = x > directionAnchor;
                    flyingButton.classList.toggle('flying-right', facingRight);
                    directionAnchor = x;
                }
                flyingButton.style.transform = `translate3d(${x}px, ${y}px, 0) rotate(${Math.sin(angle) * 8}deg)`;
            }
            frame = requestAnimationFrame(animate);
        }

        window.addEventListener('pointermove', movePointer, { passive: true });
        frame = requestAnimationFrame(animate);
        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('pointermove', movePointer);
        };
    }

    onMount(() => {
        isLight = localStorage.getItem('theme') === 'light';
        document.documentElement.classList.toggle('light', isLight);
        if (window.matchMedia('(hover: hover) and (pointer: fine)').matches) return startFlight();
    });

    async function downloadPdf() {
        downloadingPdf = true;
        try {
            const { downloadPagePdf } = await import('../download-pdf.js');
            const root = document.querySelector('[data-pdf-root]');
            const slug = location.pathname.split('/').filter(Boolean).pop() ?? 'portfolio';
            await downloadPagePdf(root ? { selector: '[data-pdf-root]', filename: `${slug}.pdf` } : { footerLink: location.pathname === '/' });
        } catch (error) {
            console.error('PDF download failed:', error);
            window.alert('Unable to generate the PDF. Please try again.');
        } finally {
            downloadingPdf = false;
        }
    }

    function toggleTheme() {
        const applyTheme = () => {
            isLight = !isLight;
            document.documentElement.classList.toggle('light', isLight);
            localStorage.setItem('theme', isLight ? 'light' : 'dark');
            flushSync();
        };

        if (document.startViewTransition && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
            document.documentElement.classList.toggle('theme-closing', isLight);
            const transition = document.startViewTransition(applyTheme);
            themeTransition = transition;
            transition.finished.finally(() => {
                if (themeTransition === transition) {
                    document.documentElement.classList.remove('theme-closing');
                }
            });
        } else {
            applyTheme();
        }
    }
</script>
<svelte:window onkeydown={(event) => {
    if (event.key === 'Escape' && menuOpen) {
        menuOpen = false;
        menuButton?.focus();
    }
}} />


<header
    data-pdf-exclude
    class="sticky top-0 z-50 border-b border-[var(--ds-hairline)] bg-[var(--ds-canvas)]"
>
    <div class="navbar-inner mx-auto flex min-h-16 max-w-[1200px] items-center justify-between gap-3 px-6 py-3">
        <div class="navbar-identity flex min-w-0 flex-col">
            <Link
                href="/"
                class="text-[14px] font-medium tracking-tight text-[var(--ds-ink-strong)] hover:text-[var(--ds-primary)]"
            >
                {profile.name}
            </Link>
            <span class="navbar-role" title={profile.role}>{profile.role}</span>
        </div>

        <nav class="navbar-actions flex items-center gap-2 sm:gap-3" aria-label="Primary actions">
            <div id="navbar-extra-actions" class:open={menuOpen} class="navbar-extra-actions">
            <button
                type="button"
                onclick={toggleTheme}
                aria-label={isLight ? 'Switch to dark mode' : 'Switch to light mode'}
                title={isLight ? 'Switch to dark mode' : 'Switch to light mode'}
                class="inline-flex h-11 w-11 cursor-pointer items-center justify-center rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] text-[var(--ds-ink)] transition-colors hover:border-[var(--ds-primary)]"
            >
                {#if isLight}
                    <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20.9 13.1A9 9 0 0 1 10.9 3.1a9 9 0 1 0 10 10Z" /></svg>
                {:else}
                    <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="4" /><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41" /></svg>
                {/if}
            </button>

            {#if profile.linkedinUrl}
                <a
                    href={profile.linkedinUrl}
                    target="_blank"
                    rel="noreferrer"
                    aria-label="Open LinkedIn profile"
                    title="LinkedIn"
                    class="inline-flex h-11 w-11 items-center justify-center rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] text-[var(--ds-ink)] transition-colors hover:border-[var(--ds-primary)]"
                >
                    <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="currentColor"><path d="M6.5 8.5A1.5 1.5 0 1 0 6.5 5.5a1.5 1.5 0 0 0 0 3ZM5 9.75h3v9.25H5V9.75Zm5 0h2.87v1.26h.04c.4-.76 1.37-1.56 2.82-1.56 3.02 0 3.58 1.99 3.58 4.58V19h-3v-4.4c0-1.05-.02-2.4-1.47-2.4-1.47 0-1.69 1.15-1.69 2.32V19h-3V9.75Z" /></svg>
                </a>
            {/if}

            <button
                type="button"
                onclick={downloadPdf}
                disabled={downloadingPdf}
                aria-label={downloadingPdf ? 'Preparing PDF' : 'Download PDF'}
                title={downloadingPdf ? 'Preparing PDF' : 'Download PDF'}
                class="inline-flex h-11 w-11 items-center justify-center rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] text-[var(--ds-ink)] transition-colors hover:border-[var(--ds-primary)] disabled:cursor-wait disabled:opacity-60"
            >
                <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12m-4-4 4 4 4-4M4 17v3h16v-3" /></svg>
            </button>
            </div>

            <a
                href={`mailto:${profile.email}`}
                bind:this={hireButton}
                class:in-flight={isFlying}
                class="hire-button inline-flex min-h-11 items-center gap-2 rounded-[6px] bg-[var(--ds-primary)] px-4 text-[14px] font-medium leading-none text-[var(--ds-on-primary)] transition-colors hover:opacity-90"
            >
                <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m4 7 8 6 8-6" /></svg>
                Hire Me
            </a>
            <button
                bind:this={menuButton}
                type="button"
                class="navbar-menu-button"
                aria-label={menuOpen ? 'Close menu' : 'Open menu'}
                aria-expanded={menuOpen}
                aria-controls="navbar-extra-actions"
                onclick={() => menuOpen = !menuOpen}
            >
                <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
                    {#if menuOpen}<path d="M5 5l14 14M19 5 5 19" />{:else}<path d="M4 7h16M4 12h16M4 17h16" />{/if}
                </svg>
            </button>
        </nav>
    </div>
</header>

<a bind:this={flyingButton} href={`mailto:${profile.email}`} data-pdf-exclude class:visible={isFlying} class="flying-hire" onpointerenter={() => flightPaused = true} onpointerleave={() => flightPaused = false} onfocus={() => flightPaused = true} onblur={() => flightPaused = false}>
    <svg class="flying-bird" viewBox="0 0 76 52" fill="none" aria-hidden="true">
        <path d="M64 24 76 26" stroke="currentColor" stroke-width="1.5" />
        <path d="M19 30 6 24l7 12-8 6 16-2" fill="currentColor" />
        <path d="M16 32c2-10 13-16 25-12 5-5 12-4 15 1l8 3-8 3c-2 10-11 15-22 14-9 0-15-3-18-9Z" fill="currentColor" />
        <path class="bird-wing" d="M25 31c4-2 7-11 5-20 9 5 13 12 11 20-4 6-10 6-16 0Z" fill="var(--ds-primary-soft)" stroke="currentColor" stroke-width="1.5" />
        <circle cx="51" cy="22" r="1.5" fill="var(--ds-canvas)" />
    </svg>
    <svg aria-hidden="true" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m4 7 8 6 8-6" /></svg>
    Hire Me
</a>

<style>
    .navbar-extra-actions {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .navbar-menu-button { display: none; }

    @media (max-width: 600px) {
        .navbar-inner { position: relative; }
        .navbar-identity { flex: 1 1 0; }
        .navbar-identity :global(a), .navbar-identity :global(.navbar-role) {
            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
        }
        .navbar-actions { flex: none; }
        .navbar-extra-actions {
            position: absolute;
            top: calc(100% + 8px);
            right: 20px;
            display: none;
            padding: 8px;
            border: 1px solid var(--ds-hairline);
            border-radius: 8px;
            background: var(--ds-canvas);
        }
        .navbar-extra-actions.open { display: flex; }
        .navbar-menu-button {
            display: inline-flex;
            width: 44px;
            height: 44px;
            align-items: center;
            justify-content: center;
            border: 1px solid var(--ds-hairline);
            border-radius: 6px;
            background: var(--ds-canvas);
            color: var(--ds-ink);
            cursor: pointer;
        }
    }

    .hire-button.in-flight {
        background: var(--ds-canvas-soft);
        color: var(--ds-ink);
    }

    .flying-hire {
        position: fixed;
        top: 0;
        left: 0;
        z-index: 100;
        display: inline-flex;
        align-items: center;
        gap: 8px;
        min-height: 44px;
        padding: 0 16px;
        border-radius: 6px;
        background: var(--ds-primary);
        color: var(--ds-on-primary);
        font-size: 14px;
        font-weight: 500;
        line-height: 1;
        visibility: hidden;
        opacity: 0;
        pointer-events: none;
        transition: opacity 300ms ease, visibility 0s linear 300ms;
        will-change: transform;
    }

    .flying-hire.visible {
        visibility: visible;
        opacity: 1;
        pointer-events: auto;
        transition: opacity 300ms ease;
    }

    .flying-bird {
        position: absolute;
        left: -73px;
        width: 76px;
        height: 52px;
        color: var(--ds-ink);
        overflow: visible;
        transition: left 250ms ease, transform 250ms ease;
    }

    :global(.flying-right) .flying-bird {
        left: calc(100% - 3px);
        transform: scaleX(-1);
    }

    .bird-wing {
        transform-origin: 33px 31px;
        animation: flap-wing 120ms ease-in-out infinite alternate;
    }

    @keyframes flap-wing {
        from { transform: rotate(-22deg) scaleY(0.85); }
        to { transform: rotate(22deg) scaleY(1.05); }
    }

    @media (prefers-reduced-motion: reduce) {
        .flying-hire { display: none; }
    }
</style>
