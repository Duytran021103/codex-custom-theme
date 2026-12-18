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
    const sharpWallpaper=!!original && bg.includes(original);
    const correctImage=chatSurface||unknownSurface||!soft ? sharpWallpaper : bg.includes(soft);
    const clear=e=>{
        const style=getComputedStyle(e);
        return style.backgroundColor==='rgba(0, 0, 0, 0)' && style.backgroundImage==='none';
    };
    const backings=[...document.querySelectorAll('[data-app-shell-surface-backing],[data-cct-backing]')].filter(e=>e.getBoundingClientRect().width>0);
    const spacePanels=page?.querySelectorAll('[data-space-browse] [data-app-shell-inline-page-header] .bg-surface.min-h-full.w-full') || [];
    const mainVisible=backings.length>0 && backings.every(clear) && [...spacePanels].every(clear);
    const header=page?.querySelector('header[data-app-shell-titlebar],[data-cct-titlebar]');
    const transparentHeader=!!header && clear(header);
    const bar=document.getElementById('cct-bar');
    const nav=bar?.closest('[data-cct-sidebar]');
    const sidebar=!!nav;
    const sidebarEdge=sidebar && getComputedStyle(nav,'::after').inlineSize==='1px';
    const button=bar?.querySelector('button');
    const rect=button?.getBoundingClientRect();
    const controlVisible=!!rect && rect.width>0 && rect.height>0 &&
        button.contains(document.elementFromPoint(rect.x+rect.width/2,rect.y+rect.height/2));
    const dialog=document.getElementById('cct-dialog');
    const studioReady=!!dialog && !dialog.hasAttribute('data-cct-build-error') &&
        typeof dialog.showModal==='function' && !!button && !button.disabled && typeof button.onclick==='function';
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
    const replyFrame=root.dataset.cctReply==='none'||(
        expected.every(md=>!!md.closest('[data-cct-reply-body]')) &&
        replies.every(e=>framed(e) && !e.parentElement?.closest('[data-cct-reply-body]')));
    const chatOk=!chatSurface||(sharpWallpaper && transparentHeader && sidebarEdge && composerFrame && composerLayersClear &&
        (!bubble||framed(bubble)) && replyFrame);
    const usageWidget=any('#cct-usage');
    const ok=!unknownSurface && !usageWidget && wallpaper && mainVisible && controlVisible && sidebar && composer &&
        !liveBlur && chatOk && correctImage && studioReady;
    return {ok,chatSurface,home,unknownSurface,sharpWallpaper,transparentHeader,mainVisible,controlVisible,
        wallpaper,sidebar,sidebarEdge,composer,composerFrame,composerLayersClear,studioReady,replyFrame,answers:replies.length,
        usageWidget,userBubble,areas:areas.length,liveBlur,selectorsFallback:root.hasAttribute('data-cct-selector-fallback')};
})()
