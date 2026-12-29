function mountThemeShell(doc, bar, dialog, render, defaults, custom, verify, upgraded) {
    const root = doc.documentElement;
    // Accept attribute selectors only. No CSS rules, scripts, wildcards or :has() in overrides.
    const simple = /^[a-z]*(?:\[(?:data-(?!cct)[a-z0-9-]+|aria-[a-z-]+|role)(?:="[a-zA-Z0-9_:.-]+")?\])+$/;
    function safeSelector(s) {
        if (typeof s!=='string' || s.length>160) return false;
        const parts=s.split(' ');
        return parts.length<=2 && parts.every((p,i)=>simple.test(p) || (!i && parts.length===2 && /^(aside|nav|header|main)$/.test(p))) &&
            CSS.supports('selector('+s+')');
    }
    const rules = {};
    let invalid = !custom || typeof custom !== 'object' || Array.isArray(custom);
    for (const [key, base] of Object.entries(defaults)) {
        const list = Object.hasOwn(custom || {}, key) ? custom[key] : base;
        const valid = Array.isArray(list) && list.length > 0 && list.length <= 16 &&
            list.every(safeSelector);
        if (!valid) invalid = true;
        rules[key] = (valid ? [...new Set([...list,...base])] : base).join(',');
    }
    root.toggleAttribute('data-cct-selector-fallback', invalid);
    const select = keys => keys.map(k => rules[k]).join(',');
    const routes = select(['page','sidebar','navigation','home','homeTab','other','otherTab',
        'main','titlebar','toolbar','transcript','thread','footer','composer']);
    const replyParts = select(['answer','reply','markdown','exclude']);
    const activity = '[data-turn-activity-window]';
    const otherExclusions = rules.exclude.split(',').filter(s=>s!==activity).join(',');
    const finalAnswer = '[data-turn-response="answer"],[data-local-conversation-final-assistant],'+
        '[data-chatgpt-assistant-response][data-final-response],[data-conversation-role="assistant"][data-final-response]';
    const structure = [routes, replyParts, rules.backing, rules.bubble, rules.input].join(',');
    const attrs = selector => new Set(Array.from(selector.matchAll(/\[([\w-]+)/g), m => m[1]));
    const routeAttrs = attrs(routes);
    const replyAttrs = attrs(replyParts);
    const surfaceKeys = ['main','backing','composer','input','bubble','markdown'];
    const observed = attrs(structure);
    const markers = ['repair','clear','thread-footer','reply-body','sidebar','page','titlebar','main',
        'backing','composer','input','bubble','markdown'];
    const mark = (el, key, value=true) => el?.toggleAttribute('data-cct-'+key, value);
    const matches = (el, key) => el?.matches(rules[key]) || !!el?.querySelector(rules[key]);
    let nav, page, header, route, timer, previousReport;
    let preflight = upgraded, awaitingAnswer = true, healthyThreadReported = false;

    function clearAncestors(el) {
        for (; el && el !== doc.body; el=el.parentElement) {
            if (el.hasAttribute('data-cct-clear')) break;
            mark(el,'clear');
        }
    }

    // Reconcile only the affected response, never a transcript on every streamed token.
    function markReply(answer) {
        const bodies = new Set();
        // Codex 26.1215 also wraps final answers in an activity window. Only
        // accept that outer wrapper, never a tool or an activity inside an answer.
        const boundary = answer.closest(rules.exclude);
        const wrappedFinal = boundary?.matches(activity) && answer.matches(finalAnswer) &&
            (!otherExclusions || !answer.closest(otherExclusions));
        if (answer.matches(rules.answer) && (!boundary || wrappedFinal)) {
            for (const md of answer.querySelectorAll(rules.markdown)) {
                if (md.closest(rules.exclude) !== boundary || md.closest(rules.answer) !== answer) continue;
                const host = md.closest(rules.reply);
                const body = host && answer.contains(host) ? host : md;
                bodies.add(body);
            }
        }
        for (const old of answer.querySelectorAll('[data-cct-reply-body]')) {
            if (!bodies.has(old) && (!old.closest(rules.answer) || old.closest(rules.answer) === answer))
                mark(old,'reply-body',false);
        }
        for (const body of bodies) {
            if (!body.parentElement?.closest('[data-cct-reply-body]')) mark(body,'reply-body');
        }
    }

    function scan(node, replies, deep=true) {
        let changed = false;
        function visit(el) {
            if (el.matches(routes)) changed=true;
            for (const key of surfaceKeys) {
                const hit=el.matches(rules[key]);
                if (hit || el.hasAttribute('data-cct-'+key)) mark(el,key,hit);
            }
            if (el.matches(rules.footer)) mark(el.parentElement,'thread-footer');
            if (el.hasAttribute('data-cct-main') || el.hasAttribute('data-cct-composer') || el.matches(rules.transcript))
                clearAncestors(el);
            if (el.matches(replyParts)) {
                const answer=el.closest(rules.answer);
                if (answer) replies.add(answer);
            }
        }
        if (!deep || (node.hasAttributes() && node.matches(structure))) visit(node);
        if (deep && node.firstElementChild) for (const el of node.querySelectorAll(structure)) visit(el);
        return changed;
    }

    function findPage() {
        const active = doc.querySelector(rules.page);
        if (active) return active;
        // Only measure layout if the active-page marker has disappeared.
        const visible = [...doc.querySelectorAll(rules.main)].filter(e=>e.getClientRects().length);
        const main = visible.length===1 ? visible[0] : [...doc.querySelectorAll(rules.composer)]
            .find(e=>e.getClientRects().length)?.closest('main');
        return main?.closest('[data-app-shell-page-surface]') || main || null;
    }

    function syncShell() {
        const nextNav = doc.querySelector(rules.sidebar) ||
            doc.querySelector(rules.navigation)?.closest('aside,nav,[data-sidebar-flat]');
        const nextPage = findPage();
        const nextHeader = nextPage?.querySelector(rules.titlebar) ||
            nextPage?.querySelector(rules.toolbar)?.closest('header') ||
            nextPage?.querySelector('[data-app-shell-page-surface] > header,:scope > header');
        // New chat also exposes data-thread-find-composer. A transcript or footer
        // is stronger evidence than this shared composer marker.
        const homeSurface = matches(nextPage,'home');
        const chat = matches(nextPage,'transcript') || matches(nextPage,'footer') ||
            (!homeSurface && matches(nextPage,'thread'));
        const home = homeSurface || !!nextNav?.querySelector(rules.homeTab);
        const other = matches(nextPage,'other') || (!chat && !home && !!nextNav?.querySelector(rules.otherTab));
        const nextRoute = other ? 'other' : chat ? 'thread' : home ? 'home' : 'unknown';
        const changed = page!==nextPage || nav!==nextNav || header!==nextHeader || route!==nextRoute;
        if (nav!==nextNav) {
            mark(nav,'sidebar',false);
            bar.remove();
            nav=nextNav;
            mark(nav,'sidebar');
        }
        if (nav && bar.parentElement!==nav) {
            nav.prepend(bar);
            clearAncestors(nav.parentElement);
        }
        if (page!==nextPage) {
            mark(page,'page',false);
            page=nextPage;
            mark(page,'page');
        }
        if (header!==nextHeader) {
            mark(header,'titlebar',false);
            header=nextHeader;
            mark(header,'titlebar');
        }
        if (route!==nextRoute) {
            route=nextRoute;
            root.dataset.cctRoute=route;
            mark(root,'chat',route==='thread');
            mark(root,'sharp',route!=='other');
        }
        if (changed) {
            awaitingAnswer=route==='thread';
            scheduleCheck();
        }
    }

    // One settled check per transition. A single retry covers slow mounting after updates.
    function scheduleCheck() {
        clearTimeout(timer);
        timer=setTimeout(check, 850);
    }

    function check(retried=false) {
        if (doc.hidden || dialog.open) return;
        let report;
        try {
            if (preflight && !dialog.open) {
                // Exercise the actual Studio builder without opening a modal or stealing focus.
                try {
                    render();
                    const ready = dialog.querySelector('#cct-power[role="switch"][aria-checked="true"]') &&
                        dialog.querySelector('#cct-dimming') &&
                        dialog.querySelector('.studio-done') && dialog.querySelector('.studio-presets button');
                    mark(dialog,'build-error',!ready);
                    preflight=!ready;
                } catch {
                    mark(dialog,'build-error');
                } finally {
                    dialog.replaceChildren();
                }
            }
            report=verify(true);
            awaitingAnswer=route==='thread' && report.answers===0;
        } catch {
            report={ok:false,diagnosticError:true};
        }
        if ((!report.ok || report.unknownSurface) && !retried) {
            timer=setTimeout(()=>{
                // One bounded recovery pass for a partially mounted shell.
                if (report.chatSurface && (!report.replyFrame || !report.composerFrame)) {
                    const pending=new Set();
                    scan(page || doc.body,pending);
                    for (const answer of pending) markReply(answer);
                }
                syncShell();
                check(true);
            },2000);
            return;
        }
        // After a healthy thread snapshot, Rust only needs changes in health.
        // Keep running verify() on every transition, including after a recovery.
        const healthy=report.ok && !report.unknownSurface && !report.selectorsFallback;
        if (healthy && healthyThreadReported) return;
        const payload=JSON.stringify({op:'health',report});
        if (payload!==previousReport) {
            window.codexThemeActionV2(payload);
            previousReport=payload;
            healthyThreadReported=healthy && report.chatSurface && !report.home;
        }
    }

    const initial = new Set();
    scan(doc.body,initial);
    for (const answer of initial) markReply(answer);
    initial.clear();
    syncShell();
    const observer = new MutationObserver(records=>{
        let shellChanged=false;
        const replies=new Set();
        for (const record of records) {
            const target=record.target;
            if (target.nodeType!==1 || target.closest('.cct-ui')) continue;
            if (record.type==='attributes') {
                if (record.attributeName==='aria-current') {
                    if (target.matches(rules.navigation) || target.matches(rules.page) || target===page ||
                        target.matches(rules.homeTab) || target.matches(rules.otherTab)) shellChanged=true;
                    continue;
                }
                if (routeAttrs.has(record.attributeName)) shellChanged=true;
                // A page activation must not rescan the entire cached conversation.
                if (replyAttrs.has(record.attributeName)) {
                    const answer=target.closest(rules.answer);
                    if (answer) replies.add(answer);
                    else if (target.querySelector('[data-cct-reply-body]')) replies.add(target);
                }
                if (scan(target,replies,false)) shellChanged=true;
                continue;
            }
            for (const added of record.addedNodes) {
                if (added.nodeType!==1) continue;
                if (scan(added,replies)) shellChanged=true;
                // New panel wrappers can appear after the route has settled.
                if ((target===page || target.hasAttribute('data-cct-main') ||
                    target.hasAttribute('data-app-shell-page-surface')) && added.matches('div,main,section'))
                    scheduleCheck();
            }
            for (const removed of record.removedNodes) {
                if (removed.nodeType!==1) continue;
                if (removed===bar || removed.matches(routes) || (removed.firstElementChild && removed.querySelector(routes)))
                    shellChanged=true;
                if (removed.hasAttribute('data-cct-markdown') ||
                    (removed.firstElementChild && removed.querySelector('[data-cct-markdown]'))) {
                    const answer=target.closest(rules.answer);
                    if (answer) replies.add(answer);
                }
            }
        }
        for (const answer of replies) if (answer.isConnected) markReply(answer);
        if (shellChanged) syncShell();
        if (awaitingAnswer && replies.size && page?.querySelector('[data-cct-reply-body]')) {
            awaitingAnswer=false;
            scheduleCheck();
        }
    });
    observer.observe(doc.body,{childList:true,subtree:true,attributes:true,
        attributeFilter:[...observed]});
    doc.addEventListener('visibilitychange',scheduleCheck);
    dialog.addEventListener('close',scheduleCheck);

    return ()=>{
        observer.disconnect();
        clearTimeout(timer);
        doc.removeEventListener('visibilitychange',scheduleCheck);
        dialog.removeEventListener('close',scheduleCheck);
        for (const key of markers) {
            for (const el of doc.querySelectorAll('[data-cct-'+key+']')) mark(el,key,false);
        }
        delete root.dataset.cctRoute;
        delete root.dataset.cctSelectorFallback;
        delete root.dataset.cctChat;
        delete root.dataset.cctSharp;
    };
}
