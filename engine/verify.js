(()=>{
    const root=document.documentElement;
    const any=s=>!!document.querySelector(s);
    const page=document.querySelector('[data-app-shell-active-page="true"]') || document.querySelector('[data-cct-page]');
    const route=root.dataset.cctRoute;
    const home=route==='home';
    const unknownSurface=!route || route==='unknown';
    // Keep independent native evidence so a router regression cannot verify itself.
    const chatSurface=route==='thread'||home||!!page&&!page.querySelector('[data-settings-panel],[data-profile-scroll]')&&
        (page.matches('[data-rail-home-surface="home"]')||!!page.querySelector('[data-rail-chat-transcript],[data-thread-scroll-footer],[data-home-feed-composer],[data-composer-placement="home"],[data-composer-placement="thread"]'));
    const areas=[...document.querySelectorAll('[data-app-shell-main-surface],[data-app-action-timeline-scroll],[data-rail-chat-transcript],[data-sidebar-navigation-root],[data-codex-composer-root],[data-cct-main],[data-cct-sidebar],[data-cct-composer],[data-cct-titlebar],[data-cct-reply-body]')];
    const liveBlur=areas.filter(e=>getComputedStyle(e).backdropFilter.includes('blur(')).length;
    const bg=getComputedStyle(document.body).backgroundImage;
    const wallpaper=bg.includes('blob:');
    const vars=getComputedStyle(root);
    const original=vars.getPropertyValue('--cct-image').trim();
    const soft=vars.getPropertyValue('--cct-soft-image').trim();
    const bar=document.getElementById('cct-bar');
    const button=bar?.querySelector('button');
    const rect=button?.getBoundingClientRect();
    const controlVisible=!!rect && rect.width>0 && rect.height>0 &&
        button.contains(document.elementFromPoint(rect.x+rect.width/2,rect.y+rect.height/2));
    const dialog=document.getElementById('cct-dialog');
    const studioReady=!!dialog && !dialog.hasAttribute('data-cct-build-error') &&
        typeof dialog.showModal==='function' && !!button && !button.disabled && typeof button.onclick==='function';
    const usageWidget=any('#cct-usage');
    // On-demand diagnostic only. Do not store account details or depend on usage being available.
    let nativeUsage;
    if (typeof cctRepair==='undefined') {
        const usage=document.querySelector('[data-sidebar-navigation-root] button[aria-label="Usage" i]');
        const box=usage?.getBoundingClientRect();
        nativeUsage={present:!!usage,visible:!!box && box.width>0 && box.height>0 &&
            usage.checkVisibility({opacityProperty:true,visibilityProperty:true}),
            clickable:!!box && !usage.disabled &&
                usage.contains(document.elementFromPoint(box.x+box.width/2,box.y+box.height/2))};
    }
    const themeEnabled=root.hasAttribute('data-cct');
    if (bar?.dataset.themeState==='off') {
        const restored=!themeEnabled && !root.hasAttribute('data-cct-light') && !route && !original && !soft && !wallpaper &&
            ![...root.style].some(key=>key.startsWith('--cct-')) &&
            !any('[data-cct-main],[data-cct-sidebar],[data-cct-clear],[data-cct-repair],[data-cct-reply-body],[data-cct-composer],[data-cct-bubble]');
        return {ok:restored && studioReady && controlVisible && !usageWidget,themeEnabled,restored,
            studioReady,controlVisible,wallpaper,usageWidget,nativeUsage,liveBlur};
    }
    const sharpWallpaper=!!original && bg.includes(original);
    const correctImage=chatSurface||unknownSurface||!soft ? sharpWallpaper : bg.includes(soft);
    const transparent=style=>style.backgroundColor==='rgba(0, 0, 0, 0)' && style.backgroundImage==='none';
    const clear=e=>transparent(getComputedStyle(e));
    // At most six hit tests on a settled page. Only consider opaque, neutral
    // layout layers. Keep dialogs, content, editor controls and media intact.
    const protectedArea='.cct-ui,dialog,[role="dialog"],[role="menu"],[role="listbox"],[popover],'+
        '[data-cct-sidebar],[data-cct-markdown],[data-cct-reply-body],[data-cct-bubble],'+
        '[data-cct-composer],button,a,article,pre,table,figure,form,[contenteditable="true"]';
    const left=Math.max(0,document.querySelector('[data-cct-sidebar]')?.getBoundingClientRect().right||0);
    const available=innerWidth-left, seen=new Set();
    let opaquePanels=0;
    if (page && available>240 && !document.querySelector('dialog[open],[aria-modal="true"]')) {
        for (const y of [.14,.52,.82]) for (const x of [.16,.84]) {
            for (const el of document.elementsFromPoint(left+available*x,innerHeight*y)) {
                if (seen.has(el) || !el.matches('div,main,section,header')) continue;
                seen.add(el);
                if (!(el===page || page.contains(el)) || el.closest(protectedArea)) continue;
                const box=el.getBoundingClientRect();
                if (box.width<available*.82 || box.height<innerHeight*.52) continue;
                const style=getComputedStyle(el);
                if (style.backgroundImage!=='none' || style.opacity<.9 || style.position==='fixed') continue;
                const rgb=/^rgb\((\d+), (\d+), (\d+)\)$/.exec(style.backgroundColor)?.slice(1).map(Number);
                if (!rgb || Math.max(...rgb)>115 || Math.max(...rgb)-Math.min(...rgb)>24) continue;
                if (typeof cctRepair!=='undefined' && cctRepair===true) {
                    el.toggleAttribute('data-cct-repair',true);
                    if (clear(el)) continue;
                }
                opaquePanels++;
            }
        }
    }
    const repairedPanels=page?.querySelectorAll('[data-cct-repair]').length||0;
    const backings=[...document.querySelectorAll('[data-app-shell-surface-backing],[data-cct-backing]')].filter(e=>e.getBoundingClientRect().width>0);
    const spacePanels=page?.querySelectorAll('[data-space-browse] [data-app-shell-inline-page-header] .bg-surface.min-h-full.w-full') || [];
    // Codex can paint behind the chat on a pointer-events:none pseudo-element.
    // Hit testing and the host's own background cannot detect that layer.
    const backingClear=backings.length>0 && backings.every(el=>clear(el) &&
        ['::before','::after'].every(pseudo=>{
            const style=getComputedStyle(el,pseudo);
            return style.content==='none' || style.display==='none' || style.visibility==='hidden' ||
                style.opacity==='0' || transparent(style);
        }));
    const mainVisible=opaquePanels===0 && backingClear && [...spacePanels].every(clear);
    const header=page?.querySelector('header[data-app-shell-titlebar],[data-cct-titlebar]');
    const transparentHeader=!!header && clear(header);
    const nav=bar?.closest('[data-cct-sidebar]');
    const sidebar=!!nav;
    const sidebarEdge=sidebar && getComputedStyle(nav,'::after').inlineSize==='1px';
    const framed=e=>!!e && parseFloat(getComputedStyle(e).borderTopWidth)>0;
    const composer=any('[data-codex-composer-root],[data-cct-composer]');
    const input=page?.querySelector('[data-cct-composer] [data-cct-input]');
    const composerFrame=framed(input);
    const composerLayersClear=!!input && [...input.querySelectorAll('[data-composer-body],[data-composer-trailing-controls]')]
        .every(e=>!e.getClientRects().length || clear(e));
    const bubble=page?.querySelector('[data-user-message-bubble],[data-cct-bubble]');
    const userBubble=!!bubble;
    const replies=page ? [...page.querySelectorAll('[data-cct-reply-body]')] : [];
    const expected=page ? [...page.querySelectorAll('[data-turn-response="answer"] [data-markdown-text-style="assistant-message"],[data-local-conversation-final-assistant] [data-cct-markdown]')] : [];
    const replyFrame=root.dataset.cctReply==='none'||(root.dataset.cctReply==='bubble' &&
        expected.every(md=>!!md.closest('[data-cct-reply-body]')) &&
        replies.every(e=>framed(e) && !e.parentElement?.closest('[data-cct-reply-body]')));
    const chatOk=!chatSurface||(sharpWallpaper && transparentHeader && sidebarEdge && composerFrame && composerLayersClear &&
        (!bubble||framed(bubble)) && replyFrame);
    const ok=themeEnabled && !unknownSurface && !usageWidget && wallpaper && mainVisible && controlVisible && sidebar && composer &&
        !liveBlur && chatOk && correctImage && studioReady;
    return {ok,themeEnabled,nativeUsage,chatSurface,home,unknownSurface,sharpWallpaper,transparentHeader,mainVisible,backingClear,controlVisible,
        wallpaper,sidebar,sidebarEdge,composer,composerFrame,composerLayersClear,studioReady,replyFrame,answers:replies.length,
        usageWidget,userBubble,opaquePanels,repairedPanels,areas:areas.length,liveBlur,selectorsFallback:root.hasAttribute('data-cct-selector-fallback')};
})()
