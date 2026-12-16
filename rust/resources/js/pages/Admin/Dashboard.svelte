<script>
    import { Link, router } from '@inertiajs/svelte';

    let { profile, skills, portfolios, views, uploads = [] } = $props();

    let activeTab = $state('profile');
    let statusMessage = $state('');

    // Profile state
    let profileForm = $state({ linkedinUrl: '', educationInstitution: '', educationDegree: '', educationPeriod: '', ...profile });

    // Skills state
    let usedAtWork = $state(skills.used_at_work.map((item) => ({ ...item, original_name: item.name })));
    let unusedSkills = $state(skills.unused.map((item) => ({ ...item, original_name: item.name })));
    let skillErrors = $state({});
    let availableSkillNames = $derived(
        Array.from(new Set([...usedAtWork, ...unusedSkills].map((s) => s.name.trim()).filter(Boolean))),
    );

    // Portfolios state
    let portfolioList = $state(portfolios.map((item) => ({ ...item })));

    // Views (HTML Embeds) state
    let viewsMap = $state({ ...views });
    let viewSlugs = $derived(Object.keys(viewsMap));
    let draggedEmbed = $state(null);
    let viewError = $state('');
    let selectedSlug = $state(Object.keys(views)[0] ?? '');
    let viewForm = $state(
        Object.keys(views)[0]
            ? { ...views[Object.keys(views)[0]] }
            : {
                  title: '',
                  subtitle: '',
                  embedHtml: '<div class="embed-article">\n  <h3>Overview</h3>\n  <p>Write your HTML embed here.</p>\n</div>',
              },
    );

    // Uploads state
    let uploadedImages = $state([...uploads]);
    let uploading = $state(false);
    let uploadError = $state('');

    function notify(message) {
        statusMessage = message;
        setTimeout(() => {
            if (statusMessage === message) {
                statusMessage = '';
            }
        }, 3000);
    }

    function selectView(slug) {
        selectedSlug = slug;
        if (viewsMap[slug]) {
            viewForm = { skills: [], ...viewsMap[slug] };
        }
    }

    function createNewView() {
        selectedSlug = '';
        viewForm = {
            skills: [],
            title: '',
            subtitle: '',
            embedHtml: '<div class="embed-article">\n  <h3>Overview</h3>\n  <p>Write your HTML embed here.</p>\n</div>',
        };
    }

    function saveProfile(event) {
        event.preventDefault();
        router.put('/admin/profile', { ...profileForm, linkedinUrl: profileForm.linkedinUrl ?? '' }, {
            preserveScroll: true,
            onSuccess: () => notify('Profile saved.'),
            onError: (errors) => {
                const [field, message] = Object.entries(errors)[0] ?? [];
                notify(field ? `${field}: ${message}` : 'Unable to save the profile.');
            },
        });
    }

    function saveSkills(event) {
        event.preventDefault();
        skillErrors = {};
        const renames = new Map(
            [...usedAtWork, ...unusedSkills]
                .filter((skill) => skill.original_name != null && skill.original_name !== skill.name)
                .map((skill) => [skill.original_name.toLowerCase(), skill.name]),
        );
        router.put(
            '/admin/skills',
            {
                used_at_work: usedAtWork,
                unused: unusedSkills,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    const renameSkills = (names) => names?.map((name) => renames.get(name.toLowerCase()) ?? name);
                    for (const portfolio of portfolioList) {
                        if (portfolio.skills) portfolio.skills = renameSkills(portfolio.skills);
                    }
                    for (const view of Object.values(viewsMap)) {
                        if (view.skills) view.skills = renameSkills(view.skills);
                    }
                    if (viewForm.skills) viewForm.skills = renameSkills(viewForm.skills);
                    for (const skill of [...usedAtWork, ...unusedSkills]) {
                        skill.original_name = skill.name;
                    }
                    notify('Skills saved.');
                },
                onError: (errors) => (skillErrors = errors),
            },
        );
    }

    function savePortfolios(event) {
        event.preventDefault();
        router.put(
            '/admin/portfolios',
            { portfolios: portfolioList },
            {
                preserveScroll: true,
                onSuccess: (page) => {
                    portfolioList = page.props.portfolios.map((item) => ({ ...item }));
                    notify('Portfolios saved.');
                },
            },
        );
    }
    function relevantEmbeds(portfolio) {
        const skillNames = new Set((portfolio.skills ?? [portfolio.name]).map((skill) => skill.toLowerCase()));
        const order = portfolio.embed_order ?? [];
        return Object.entries(viewsMap)
            .filter(([, view]) => view.portfolioKey && view.portfolioKey === portfolio.portfolioKey)
            .sort(([slugA, a], [slugB, b]) => {
                const aIndex = order.indexOf(slugA);
                const bIndex = order.indexOf(slugB);
                if (aIndex !== -1 || bIndex !== -1) {
                    return (aIndex === -1 ? Infinity : aIndex) - (bIndex === -1 ? Infinity : bIndex);
                }
                return (a.order ?? 0) - (b.order ?? 0);
            });
    }

    function moveEmbed(portfolio, from, to) {
        const slugs = relevantEmbeds(portfolio).map(([slug]) => slug);
        const oldIndex = slugs.indexOf(from);
        const newIndex = slugs.indexOf(to);
        if (oldIndex === -1 || newIndex === -1 || oldIndex === newIndex) return;
        slugs.splice(oldIndex, 1);
        slugs.splice(newIndex, 0, from);
        portfolio.embed_order = slugs;
    }



    function saveView(event) {
        event.preventDefault();
        viewError = '';
        router.put('/admin/views', { ...viewForm, original_slug: selectedSlug || null }, {
            preserveScroll: true,
            onSuccess: (page) => {
                const oldSlug = selectedSlug;
                viewsMap = { ...page.props.views };
                const entry = Object.entries(viewsMap).find(([, view]) => view.title === viewForm.title);
                if (entry) {
                    selectedSlug = entry[0];
                    viewForm = { skills: [], ...entry[1] };
                    for (const portfolio of portfolioList) {
                        if (portfolio.embed_order) {
                            portfolio.embed_order = portfolio.embed_order.map((slug) => slug === oldSlug ? selectedSlug : slug);
                        }
                    }
                    for (const skill of [...usedAtWork, ...unusedSkills]) {
                        if (skill.embed_order) {
                            skill.embed_order = skill.embed_order.map((slug) => slug === oldSlug ? selectedSlug : slug);
                        }
                    }
                }
                notify('Embed saved.');
            },
            onError: (errors) => (viewError = errors.title ?? 'Unable to save the embed. Check the form and try again.'),
        });
    }

    function deleteView(slug) {
        router.delete(`/admin/views/${slug}`, {
            preserveScroll: true,
            onSuccess: () => {
                const next = { ...viewsMap };
                delete next[slug];
                viewsMap = next;
                const remaining = Object.keys(next);
                if (remaining.length > 0) {
                    selectView(remaining[0]);
                } else {
                    createNewView();
                }
                notify(`Deleted /view/${slug}.`);
            },
        });
    }

    function deleteImage(img) {
        if (!window.confirm(`Delete ${img.filename}? Embeds that use this image will show a broken image.`)) {
            return;
        }
        uploadError = '';
        router.delete(`/admin/uploads/${encodeURIComponent(img.filename)}`, {
            preserveScroll: true,
            onSuccess: (page) => {
                uploadedImages = [...page.props.uploads];
                notify(`Deleted ${img.filename}`);
            },
            onError: () => (uploadError = `Unable to delete ${img.filename}.`),
        });
    }

    function xsrfToken() {
        const cookie = document.cookie.split('; ').find((item) => item.startsWith('XSRF-TOKEN='));
        return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
    }

    async function handleImageUpload(event) {
        const file = event.target.files?.[0];
        if (!file) {
            return;
        }

        uploading = true;
        uploadError = '';

        const formData = new FormData();
        formData.append('image', file);

        const csrfToken = xsrfToken();

        try {
            const response = await fetch('/admin/uploads', {
                method: 'POST',
                headers: {
                    'X-XSRF-TOKEN': csrfToken,
                    Accept: 'application/json',
                },
                body: formData,
            });
            if (response.redirected && new URL(response.url).pathname === '/admin') {
                window.location.assign('/admin');
                return;
            }

            if (!response.ok) {
                uploadError = 'Upload failed. Ensure the file is an image under 5MB.';
                return;
            }

            const data = await response.json();
            uploadedImages = [data, ...uploadedImages];
            notify(`Uploaded ${data.filename}`);
        } catch {
            uploadError = 'Network error while uploading image.';
        } finally {
            uploading = false;
            event.target.value = '';
        }
    }

    async function handleProfilePhotoUpload(event) {
        const file = event.target.files?.[0];
        if (!file) {
            return;
        }

        uploading = true;
        uploadError = '';

        const formData = new FormData();
        formData.append('image', file);

        const csrfToken = xsrfToken();

        try {
            const response = await fetch('/admin/uploads', {
                method: 'POST',
                headers: {
                    'X-XSRF-TOKEN': csrfToken,
                    Accept: 'application/json',
                },
                body: formData,
            });
            if (response.redirected && new URL(response.url).pathname === '/admin') {
                window.location.assign('/admin');
                return;
            }

            if (!response.ok) {
                uploadError = 'Upload failed. Ensure the file is an image under 5MB.';
                return;
            }

            const data = await response.json();
            profileForm.photo = data.url;
            uploadedImages = [data, ...uploadedImages];
            notify('Profile photo updated. Click Save Profile to apply.');
        } catch {
            uploadError = 'Network error while uploading image.';
        } finally {
            uploading = false;
            event.target.value = '';
        }
    }

    function insertImageTag(url, filename) {
        const tag = `\n<img src="${url}" alt="${filename}" loading="lazy" decoding="async" class="my-4 rounded-lg" />`;
        viewForm.embedHtml = `${viewForm.embedHtml}${tag}`;
        notify(`Inserted ${url} into HTML editor.`);
    }

    function copyUrl(url) {
        navigator.clipboard?.writeText(url);
        notify(`Copied ${url}`);
    }

    function logout() {
        router.post('/admin/logout');
    }

    function handlePortfolioCsvUpload(event) {
        const file = event.target.files?.[0];
        if (!file) {
            return;
        }

        router.post(
            '/admin/portfolios/import-csv',
            { csv: file },
            {
                forceFormData: true,
                preserveScroll: true,
                onSuccess: (pageProps) => {
                    if (pageProps.props?.portfolios) {
                        portfolioList = pageProps.props.portfolios.map((item) => ({ ...item }));
                    }
                    notify('Portfolios imported from CSV.');
                },
                onError: () => {
                    notify('CSV import failed. Check format and try again.');
                },
                onFinish: () => {
                    event.target.value = '';
                },
            },
        );
    }
</script>

<svelte:head>
    <title>Admin Dashboard — {profileForm.name}</title>
</svelte:head>

<div class="min-h-screen bg-[var(--ds-canvas)] text-[var(--ds-ink)]">
    <header class="sticky top-0 z-20 border-b border-[var(--ds-hairline)] bg-[var(--ds-canvas)]/90 backdrop-blur">
        <div class="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
            <div class="flex items-center gap-3">
                <span class="rounded-full bg-[var(--ds-primary)] px-3 py-1 text-[11px] font-medium tracking-[1.4px] uppercase text-[var(--ds-on-primary)]">Admin</span>
                <span class="font-display text-[20px] text-[var(--ds-ink-strong)]">Content Manager</span>
            </div>
            <div class="flex items-center gap-4 text-[14px]">
                <Link href="/" class="text-[var(--ds-primary-soft)] hover:underline">View Site</Link>
                <button type="button" onclick={logout} class="cursor-pointer rounded-[6px] border border-[var(--ds-hairline)] px-3 py-1.5 text-[13px] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]">
                    Logout
                </button>
            </div>
        </div>
    </header>

    <main class="mx-auto max-w-5xl px-6 py-8">
        {#if statusMessage}
            <div class="mb-6 rounded-[8px] border border-[var(--ds-primary)]/40 bg-[var(--ds-canvas-soft)] px-4 py-3 text-[13px] text-[var(--ds-primary-soft)]">
                {statusMessage}
            </div>
        {/if}

        <nav class="mb-8 flex flex-wrap gap-2 border-b border-[var(--ds-hairline)] pb-4">
            {#each [
                { id: 'profile', label: 'Profile' },
                { id: 'skills', label: 'Skills' },
                { id: 'portfolios', label: 'Portfolios' },
                { id: 'views', label: 'HTML Embeds & Images' },
            ] as tab}
                <button
                    type="button"
                    onclick={() => (activeTab = tab.id)}
                    class={`cursor-pointer rounded-[8px] px-4 py-2 text-[14px] font-medium transition ${
                        activeTab === tab.id
                            ? 'bg-[var(--ds-primary)] text-[var(--ds-on-primary)]'
                            : 'border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]'
                    }`}
                >
                    {tab.label}
                </button>
            {/each}
        </nav>

        {#if activeTab === 'profile'}
            <form onsubmit={saveProfile} class="space-y-4 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6">
                <h2 class="font-display text-[24px] text-[var(--ds-ink-strong)]">Profile</h2>
                <div class="grid gap-4 sm:grid-cols-2">
                    <div>
                        <label class="block text-[13px] font-medium">Name</label>
                        <input type="text" bind:value={profileForm.name} required class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <label class="block text-[13px] font-medium">Role</label>
                        <input type="text" bind:value={profileForm.role} required class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <label class="block text-[13px] font-medium">LinkedIn URL</label>
                        <input type="url" bind:value={profileForm.linkedinUrl} placeholder="https://www.linkedin.com/in/..." class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <label class="block text-[13px] font-medium">Email</label>
                        <input type="email" bind:value={profileForm.email} required class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <span class="block text-[13px] font-medium">Profile Photo</span>
                        <div class="mt-1.5 flex items-center gap-3">
                            <img src={profileForm.photo} alt={profileForm.name} class="h-10 w-10 rounded-full border border-[var(--ds-hairline)] object-cover" />
                            <label class="cursor-pointer rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 py-2 text-[13px] font-medium text-[var(--ds-ink)] hover:border-[var(--ds-primary)]">
                                {uploading ? 'Uploading...' : 'Upload / Ganti Gambar'}
                                <input type="file" accept="image/*" onchange={handleProfilePhotoUpload} class="hidden" />
                            </label>
                        </div>
                    </div>
                </div>
                <div class="grid gap-4 md:grid-cols-3">
                    <div>
                        <label class="block text-[13px] font-medium">Education: Institution</label>
                        <input type="text" bind:value={profileForm.educationInstitution} placeholder="University name" class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <label class="block text-[13px] font-medium">Education: Degree</label>
                        <input type="text" bind:value={profileForm.educationDegree} placeholder="Bachelor of Computer Science" class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                    <div>
                        <label class="block text-[13px] font-medium">Education: Period</label>
                        <input type="text" bind:value={profileForm.educationPeriod} placeholder="2014 - 2018" class="mt-1.5 h-10 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]" />
                    </div>
                </div>
                <div>
                    <label class="block text-[13px] font-medium">Motto</label>
                    <textarea rows="3" bind:value={profileForm.motto} required class="mt-1.5 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] p-3.5 text-[14px] outline-none focus:border-[var(--ds-primary)]"></textarea>
                </div>
                <button type="submit" class="cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-5 py-2.5 text-[14px] font-medium text-[var(--ds-on-primary)]">
                    Save Profile
                </button>
            </form>
        {/if}

        {#snippet skillEmbeds(skill, groupId)}
            {@const embeds = relevantEmbeds(skill)}
            {#if embeds.length}
                <p class="text-[13px] text-[var(--ds-muted)]">Related embeds: drag to reorder or use the buttons.</p>
                {#each embeds as [slug, embed], embedIndex (slug)}
                    <div draggable="true"
                        ondragstart={() => (draggedEmbed = { groupId, slug })}
                        ondragend={() => (draggedEmbed = null)}
                        ondragover={(event) => event.preventDefault()}
                        ondrop={(event) => {
                            event.preventDefault();
                            if (draggedEmbed?.groupId === groupId) moveEmbed(skill, draggedEmbed.slug, slug);
                            draggedEmbed = null;
                        }}
                        class="flex flex-wrap items-center justify-between gap-2 rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 py-2">
                        <span class="text-[13px]"><span aria-hidden="true">⠿</span> {embed.title || slug}</span>
                        <div class="flex gap-2">
                            <button type="button" disabled={embedIndex === 0} onclick={() => moveEmbed(skill, slug, embeds[embedIndex - 1][0])} aria-label={`Move ${embed.title || slug} up`} class="rounded border border-[var(--ds-hairline)] px-2 py-1 text-[13px] disabled:opacity-40">Up</button>
                            <button type="button" disabled={embedIndex === embeds.length - 1} onclick={() => moveEmbed(skill, slug, embeds[embedIndex + 1][0])} aria-label={`Move ${embed.title || slug} down`} class="rounded border border-[var(--ds-hairline)] px-2 py-1 text-[13px] disabled:opacity-40">Down</button>
                        </div>
                    </div>
                {/each}
            {/if}
        {/snippet}

        {#if activeTab === 'skills'}
            <form onsubmit={saveSkills} class="space-y-6 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6">
                {#if Object.keys(skillErrors).length}
                    <div role="alert" class="rounded-[8px] border border-red-500 p-3 text-[13px] text-red-500">
                        <p>Unable to save skills:</p>
                        <ul class="list-disc pl-5">
                            {#each Object.values(skillErrors) as error}
                                <li>{error}</li>
                            {/each}
                        </ul>
                    </div>
                {/if}
                <div class="flex items-center justify-between">
                    <h2 class="font-display text-[24px] text-[var(--ds-ink-strong)]">Used at Work</h2>
                    <button
                        type="button"
                        onclick={() => (usedAtWork = [{ name: '', embed_order: [] }, ...usedAtWork])}
                        class="cursor-pointer rounded-[6px] border border-[var(--ds-hairline)] px-3 py-1.5 text-[13px]"
                    >
                        + Add Skill
                    </button>
                </div>
                <div class="space-y-3">
                    {#each usedAtWork as skill, index}
                        <div class="space-y-3 rounded-[8px] border border-[var(--ds-hairline)] p-3">
                            <div class="flex gap-3">
                                <input type="text" placeholder="Skill name" bind:value={skill.name} required class="h-9 min-w-0 flex-1 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 text-[14px]" />
                                <button type="button" onclick={() => (usedAtWork = usedAtWork.filter((_, i) => i !== index))} class="text-[13px] text-red-500">Remove</button>
                            </div>
                            {@render skillEmbeds(skill, `work-${index}`)}
                        </div>
                    {/each}
                </div>

                <div class="flex items-center justify-between border-t border-[var(--ds-hairline)] pt-6">
                    <h2 class="font-display text-[24px] text-[var(--ds-ink-strong)]">Unused / Exploring</h2>
                    <button
                        type="button"
                        onclick={() => (unusedSkills = [{ name: '', embed_order: [] }, ...unusedSkills])}
                        class="cursor-pointer rounded-[6px] border border-[var(--ds-hairline)] px-3 py-1.5 text-[13px]"
                    >
                        + Add Skill
                    </button>
                </div>
                <div class="space-y-3">
                    {#each unusedSkills as skill, index}
                        <div class="space-y-3 rounded-[8px] border border-[var(--ds-hairline)] p-3">
                            <div class="flex gap-3">
                                <input type="text" placeholder="Skill name" bind:value={skill.name} required class="h-9 min-w-0 flex-1 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 text-[14px]" />
                                <button type="button" onclick={() => (unusedSkills = unusedSkills.filter((_, i) => i !== index))} class="text-[13px] text-red-500">Remove</button>
                            </div>
                            {@render skillEmbeds(skill, `unused-${index}`)}
                        </div>
                    {/each}
                </div>

                <button type="submit" class="cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-5 py-2.5 text-[14px] font-medium text-[var(--ds-on-primary)]">
                    Save Skills
                </button>
            </form>
        {/if}

        {#if activeTab === 'portfolios'}
            <form onsubmit={savePortfolios} class="space-y-6 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="font-display text-[24px] text-[var(--ds-ink-strong)]">Portfolios</h2>
                    <div class="flex flex-wrap items-center gap-2">
                        <a
                            href="/admin/portfolios/sample-csv"
                            class="rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 py-1.5 text-[13px] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]"
                        >
                            Download Sample CSV
                        </a>
                        <label class="cursor-pointer rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 py-1.5 text-[13px] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]">
                            Upload CSV
                            <input type="file" accept=".csv,text/csv" onchange={handlePortfolioCsvUpload} class="hidden" />
                        </label>
                        <button
                            type="button"
                            onclick={() =>
                                (portfolioList = [
                                    ...portfolioList,
                                    { company: '', role: '', period: '', summary: '', slug: '', skills: [] },
                                ])}
                            class="cursor-pointer rounded-[6px] border border-[var(--ds-hairline)] px-3 py-1.5 text-[13px]"
                        >
                            + Add Portfolio
                        </button>
                    </div>
                </div>

                <div class="space-y-4">
                    {#each portfolioList as item, index}
                        {@const embeds = relevantEmbeds(item)}
                        <div class="space-y-3 rounded-[10px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] p-4">
                            <div class="grid gap-3 sm:grid-cols-2">
                                <input type="text" placeholder="Company" bind:value={item.company} required class="h-9 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 text-[14px]" />
                                <input type="text" placeholder="Role" bind:value={item.role} required class="h-9 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 text-[14px]" />
                                <input type="text" placeholder="Period (e.g. 2024 — Present)" bind:value={item.period} required class="h-9 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 text-[14px]" />
                                <input type="text" placeholder="View slug (e.g. fintech-ledger-core)" bind:value={item.slug} class="h-9 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 text-[14px]" />
                            </div>
                            <textarea rows="2" placeholder="Summary" bind:value={item.summary} required class="w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-3 text-[14px]"></textarea>
                            <input
                                type="text"
                                placeholder="Related skills (comma-separated, e.g. Laravel, Rust, PostgreSQL)"
                                value={(item.skills ?? []).join(', ')}
                                oninput={(e) => {
                                    item.skills = e.currentTarget.value
                                        .split(',')
                                        .map((s) => s.trim())
                                        .filter(Boolean);
                                }}
                                class="h-9 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 text-[14px]"
                            />
                            {#if availableSkillNames.length > 0}
                                <div class="flex flex-wrap gap-1.5">
                                    {#each availableSkillNames as skillName}
                                        {@const active = (item.skills ?? []).some((s) => s.toLowerCase() === skillName.toLowerCase())}
                                        <button
                                            type="button"
                                            onclick={() => {
                                                const current = item.skills ?? [];
                                                item.skills = active
                                                    ? current.filter((s) => s.toLowerCase() !== skillName.toLowerCase())
                                                    : [...current, skillName];
                                            }}
                                            class={`cursor-pointer rounded-full px-2.5 py-0.5 text-[12px] transition ${
                                                active
                                                    ? 'bg-[var(--ds-primary)] text-[var(--ds-on-primary)]'
                                                    : 'border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] text-[var(--ds-muted)] hover:border-[var(--ds-primary)]'
                                            }`}
                                        >
                                            {skillName}
                                        </button>
                                    {/each}
                                </div>
                            {/if}
                            <div class="space-y-2">
                                <p class="text-[13px] font-medium">Related embeds</p>
                                <p class="text-[13px] text-[var(--ds-muted)]">Drag to reorder, or use the move buttons. Save portfolios to apply.</p>
                                {#each embeds as [slug, embed], embedIndex (slug)}
                                    <div
                                        draggable="true"
                                        ondragstart={() => (draggedEmbed = { portfolio: index, slug })}
                                        ondragend={() => (draggedEmbed = null)}
                                        ondragover={(event) => event.preventDefault()}
                                        ondrop={(event) => {
                                            event.preventDefault();
                                            if (draggedEmbed?.portfolio === index) moveEmbed(item, draggedEmbed.slug, slug);
                                            draggedEmbed = null;
                                        }}
                                        class="flex flex-wrap items-center justify-between gap-2 rounded-[6px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] px-3 py-2"
                                    >
                                        <span class="text-[13px]"><span aria-hidden="true">⠿</span> {embed.title || slug}</span>
                                        <div class="flex gap-2">
                                            <button type="button" disabled={embedIndex === 0} onclick={() => moveEmbed(item, slug, embeds[embedIndex - 1][0])} aria-label={`Move ${embed.title || slug} up`} class="rounded border border-[var(--ds-hairline)] px-2 py-1 text-[13px] disabled:opacity-40">Up</button>
                                            <button type="button" disabled={embedIndex === embeds.length - 1} onclick={() => moveEmbed(item, slug, embeds[embedIndex + 1][0])} aria-label={`Move ${embed.title || slug} down`} class="rounded border border-[var(--ds-hairline)] px-2 py-1 text-[13px] disabled:opacity-40">Down</button>
                                        </div>
                                    </div>
                                {:else}
                                    <p class="text-[13px] text-[var(--ds-muted)]">No embeds match these skills.</p>
                                {/each}
                            </div>
                            <div class="text-right">
                                <button type="button" onclick={() => (portfolioList = portfolioList.filter((_, i) => i !== index))} class="cursor-pointer text-[13px] text-red-500">
                                    Remove
                                </button>
                            </div>
                        </div>
                    {/each}
                </div>

                <button type="submit" class="cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-5 py-2.5 text-[14px] font-medium text-[var(--ds-on-primary)]">
                    Save Portfolios
                </button>
            </form>
        {/if}

        {#if activeTab === 'views'}
            <div class="grid gap-6 lg:grid-cols-[240px_1fr]">
                <aside class="space-y-3 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-4">
                    <div class="flex items-center justify-between">
                        <h3 class="text-[13px] font-semibold uppercase tracking-wider text-[var(--ds-muted)]">Projects</h3>
                        <button type="button" onclick={createNewView} class="cursor-pointer text-[13px] text-[var(--ds-primary-soft)] hover:underline">
                            + New
                        </button>
                    </div>
                    <div class="space-y-1.5">
                        {#each viewSlugs as slug}
                            <button
                                type="button"
                                onclick={() => selectView(slug)}
                                class={`block w-full cursor-pointer rounded-[6px] px-3 py-2 text-left text-[13px] ${
                                    selectedSlug === slug
                                        ? 'bg-[var(--ds-primary)] text-[var(--ds-on-primary)]'
                                        : 'bg-[var(--ds-canvas)] text-[var(--ds-ink)] hover:border-[var(--ds-primary)]'
                                }`}
                            >
                                {viewsMap[slug].title || slug}
                            </button>
                        {/each}
                    </div>
                </aside>

                <div class="space-y-6">
                    <form onsubmit={saveView} class="space-y-4 rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6">
                        <div class="flex items-center justify-between">
                            <h2 class="font-display text-[24px] text-[var(--ds-ink-strong)]">HTML Embed Editor</h2>
                            {#if selectedSlug}
                                <div class="flex items-center gap-3">
                                    <button type="button" onclick={() => deleteView(selectedSlug)} class="cursor-pointer text-[13px] text-red-500">Delete</button>
                                </div>
                            {/if}
                        </div>

                        <div>
                            <label for="embed-title" class="block text-[13px] font-medium">Title</label>
                            <input id="embed-title" type="text" bind:value={viewForm.title} required class="mt-1 h-9 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 text-[14px]" />
                            {#if viewError}<p role="alert" class="mt-1 text-[13px] text-red-500">{viewError}</p>{/if}
                        </div>

                        <div>
                            <label class="block text-[13px] font-medium">Subtitle</label>
                            <input type="text" bind:value={viewForm.subtitle} required class="mt-1 h-9 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 text-[14px]" />
                        </div>

                        {#if portfolioList.length > 0}
                            <div>
                                <label for="embed-portfolio" class="block text-[13px] font-medium">Link from Portfolio (optional)</label>
                                <select
                                    id="embed-portfolio"
                                    value={viewForm.portfolioKey ?? ''}
                                    onchange={(e) => {
                                        viewForm.portfolioKey = e.currentTarget.value;
                                        const p = portfolioList.find((item) => item.portfolioKey === viewForm.portfolioKey);
                                        if (p) {
                                            if (!viewForm.title) {
                                                viewForm.title = p.company;
                                            }
                                            if (p.skills?.length) {
                                                viewForm.skills = Array.from(new Set([...(viewForm.skills ?? []), ...p.skills]));
                                            }
                                        }
                                    }}
                                    class="mt-1 h-9 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] px-3 text-[14px]"
                                >
                                    <option value="">-- No portfolio --</option>
                                    {#each portfolioList.filter((p) => p.portfolioKey) as p}
                                        <option value={p.portfolioKey}>{p.company} — {p.role}</option>
                                    {/each}
                                </select>
                            </div>
                        {/if}

                        <div>
                            <span class="block text-[13px] font-medium">Multi Skills</span>
                            <div class="mt-1.5 flex flex-wrap gap-1.5">
                                {#each availableSkillNames as skillName}
                                    {@const active = (viewForm.skills ?? []).some((s) => s.toLowerCase() === skillName.toLowerCase())}
                                    <button
                                        type="button"
                                        onclick={() => {
                                            const current = viewForm.skills ?? [];
                                            viewForm.skills = active
                                                ? current.filter((s) => s.toLowerCase() !== skillName.toLowerCase())
                                                : [...current, skillName];
                                        }}
                                        class={`cursor-pointer rounded-full px-2.5 py-0.5 text-[12px] transition ${
                                            active
                                                ? 'bg-[var(--ds-primary)] text-[var(--ds-on-primary)]'
                                                : 'border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] text-[var(--ds-muted)] hover:border-[var(--ds-primary)]'
                                        }`}
                                    >
                                        {skillName}
                                    </button>
                                {/each}
                            </div>
                        </div>

                        <div>
                            <label class="block text-[13px] font-medium">Embed HTML Code</label>
                            <p class="mt-1 text-[13px] text-[var(--ds-muted)]">For Mermaid diagrams, use <code>&lt;pre class="mermaid"&gt;...&lt;/pre&gt;</code>.</p>
                            <textarea rows="10" bind:value={viewForm.embedHtml} required class="font-mono-code mt-1 w-full rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] p-3.5 text-[13px]"></textarea>
                        </div>

                        <button type="submit" class="cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-5 py-2.5 text-[14px] font-medium text-[var(--ds-on-primary)]">
                            Save Embed
                        </button>
                    </form>

                    <div class="rounded-[12px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas-soft)] p-6">
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <h3 class="font-display text-[20px] text-[var(--ds-ink-strong)]">Image Uploader</h3>
                                <p class="text-[13px] text-[var(--ds-muted)]">Upload images and insert their URL directly into the HTML embed editor.</p>
                            </div>
                            <label class="cursor-pointer rounded-[6px] bg-[var(--ds-primary)] px-4 py-2 text-[13px] font-medium text-[var(--ds-on-primary)]">
                                {uploading ? 'Uploading...' : 'Upload Image'}
                                <input type="file" accept="image/*" onchange={handleImageUpload} class="hidden" />
                            </label>
                        </div>

                        {#if uploadError}
                            <p class="mt-3 text-[13px] text-red-500">{uploadError}</p>
                        {/if}

                        {#if uploadedImages.length > 0}
                            <div class="mt-4 grid gap-3 sm:grid-cols-2">
                                {#each uploadedImages as img}
                                    <div class="flex items-center justify-between gap-3 rounded-[8px] border border-[var(--ds-hairline)] bg-[var(--ds-canvas)] p-3">
                                        <div class="flex items-center gap-3 overflow-hidden">
                                            <img src={img.url} alt={img.filename} class="h-10 w-10 rounded object-cover" />
                                            <span class="truncate font-mono-code text-[12px]">{img.url}</span>
                                        </div>
                                        <div class="flex shrink-0 gap-2">
                                            <button type="button" onclick={() => copyUrl(img.url)} class="cursor-pointer text-[12px] text-[var(--ds-primary-soft)] hover:underline">Copy</button>
                                            <button type="button" onclick={() => insertImageTag(img.url, img.filename)} class="cursor-pointer text-[12px] text-[var(--ds-primary-soft)] hover:underline">Insert</button>
                                            <button type="button" onclick={() => deleteImage(img)} aria-label={`Delete ${img.filename}`} class="cursor-pointer text-[12px] text-red-500 hover:underline">Delete</button>
                                        </div>
                                    </div>
                                {/each}
                            </div>
                        {/if}
                    </div>
                </div>
            </div>
        {/if}
    </main>
</div>
