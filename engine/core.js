function(config, albums, presets, icons, css, mountThemeShell, defaults, custom, verify, upgraded) {
    window.__disposeCodexTheme?.();
    const doc=document, root=doc.documentElement;
    const node=(tag,text)=>{const el=doc.createElement(tag);if(text)el.textContent=text;return el};
    const style=node('style',css);
    style.id='cct-theme-style';
    const mountedBody=doc.body, mountedHead=doc.head;
    const restoreStyle=()=>{
        if (!style.isConnected) mountedHead.append(style);
        if (config.enabled && !root.hasAttribute('data-cct')) root.dataset.cct='';
    };
    restoreStyle();
    const styleGuard=new MutationObserver(restoreStyle);
    const bar=node('div'), dialog=node('dialog'), status=node('output');
    bar.id='cct-bar';dialog.id='cct-dialog';
    for(const el of [bar,dialog])el.className='cct-ui';
    const variable=(name,value)=>root.style.setProperty('--cct-'+name,value);
    let currentUrl, currentPath, softUrl, accentCache, blurTimer, resizeTimer;
    let pending=false, queuedToggle=false, wallpaperRequest=0;
    let unmountShell, entryTimer;
    const viewport = () => ({
        width:Math.ceil(innerWidth*devicePixelRatio),
        height:Math.ceil(innerHeight*devicePixelRatio)
    });
    const viewportKey = size => [size.width,size.height].map(px=>Math.ceil(px/128)).join(':');
    let loadedViewport = viewportKey(viewport());
    let softBlur = config.tabBlur;

    function blobUrl(dataUrl) {
        const comma = dataUrl.indexOf(',');
        const mime = dataUrl.slice(5,dataUrl.indexOf(';'));
        const data = dataUrl.slice(comma+1);
        const bytes = Uint8Array.fromBase64 ? Uint8Array.fromBase64(data) : Uint8Array.from(atob(data),c=>c.charCodeAt(0));
        return URL.createObjectURL(new Blob([bytes],{type:mime}));
    }

    function setSoftWallpaper(dataUrl, blur) {
        if (softUrl) URL.revokeObjectURL(softUrl);
        softUrl = dataUrl ? blobUrl(dataUrl) : null;
        softBlur = blur;
        if (softUrl) variable('soft-image','url("'+softUrl+'")');
        else root.style.removeProperty('--cct-soft-image');
    }

    function showWallpaper(image, blur) {
        if (image.dataUrl) {
            if (currentUrl) URL.revokeObjectURL(currentUrl);
            if (currentPath !== image.filePath || !accentCache?.palette) accentCache=undefined;
            currentPath=image.filePath;
            currentUrl=blobUrl(image.dataUrl);
            variable('image','url("'+currentUrl+'")');
        }
        setSoftWallpaper(image.softDataUrl,blur);
    }

    function requestWallpaper(blur, size) {
        if (!config.enabled) return;
        const id=++wallpaperRequest;
        if (!size && blur === 0) {
            setSoftWallpaper(null,0);
            return;
        }
        window.__codexWallpaperReply = result => {
            if (result.id!==id || id!==wallpaperRequest) return;
            if (result.error) {
                status.textContent=result.error;
                return;
            }
            showWallpaper(result.image,blur);
            if (size) {
                loadedViewport=viewportKey(size);
                applyAccent(presets[config.preset]);
            }
        };
        window.codexThemeActionV2(JSON.stringify({op:'wallpaper',id,blur,viewport:size}));
    }

    function scheduleResize() {
        clearTimeout(resizeTimer);
        resizeTimer=setTimeout(()=>{
            const size=viewport();
            if (!pending && viewportKey(size)!==loadedViewport) requestWallpaper(config.tabBlur,size);
        },350);
    }

    function paletteFromHues(ambientHue, popHue, secondaryHue, saturation) {
        const sat = Math.min(saturation, 78);
        const tone = (hue, s, light, alpha = '') => 'hsl('+hue+' '+s+'% '+light+'%'+alpha+')';
        return {
            primary: tone(popHue, sat, 68),
            secondary: tone(secondaryHue, sat, 70),
            inner: tone(popHue, sat, 68, ' / 0.34'),
            divider: tone(popHue, sat, 68, ' / 0.24'),
            sidebar: tone(ambientHue, 42, 9, ' / 0.62'),
            card: 'linear-gradient(145deg,'+tone(ambientHue, 46, 13, ' / 0.86')+','+tone(ambientHue, 40, 8, ' / 0.92')+')',
            frame: 'linear-gradient(135deg,'+tone(popHue, sat, 68, ' / 0.84')+' 0%,'+tone(secondaryHue, sat, 68, ' / 0.56')+' 52%,'+tone(popHue, sat, 66, ' / 0.78')+' 100%)',
            panel: tone(ambientHue, 40, 10),
            glow: tone(popHue, sat, 68, ' / 0.28'),
            'secondary-glow': tone(secondaryHue, sat, 66, ' / 0.22')
        };
    }

    function extractAccentPalette(source) {
        const canvas = node('canvas');
        const size = 160;
        canvas.width = canvas.height = size;
        const context = canvas.getContext('2d', {willReadFrequently:true});
        context.drawImage(source,0,0,size,size);
        const data = context.getImageData(0,0,size,size).data;
        const ambient = new Float64Array(36);
        const vivid = Array.from({length:36},()=>({count:0,sum:0,peak:0,x:0,y:0}));
        const normalize = degrees => ((degrees % 360) + 360) % 360;
        const distance = (a,b) => Math.abs(((a-b+540)%360)-180);
        let colored = 0;
        for (let i=0; i<data.length; i+=4) {
            const r=data[i]/255, g=data[i+1]/255, b=data[i+2]/255;
            const high=Math.max(r,g,b), low=Math.min(r,g,b);
            const chroma=high-low, lightness=(high+low)/2;
            if (data[i+3]<192 || chroma<.04 || lightness<.10 || lightness>.92) continue;
            const sat=chroma/(1-Math.abs(2*lightness-1));
            if (sat<.18) continue;
            const sector=high===r?(g-b)/chroma:high===g?2+(b-r)/chroma:4+(r-g)/chroma;
            const hue=normalize(sector*60), angle=hue*Math.PI/180;
            const index=Math.round(hue/10)%36;
            ambient[index]+=.65+.35*chroma;
            colored++;
            if (sat<.45) continue;
            const weight=sat**2.4 * chroma**1.4 * (.45+.85*(1-Math.abs(lightness-.52)));
            const bucket=vivid[index];
            bucket.count++;
            bucket.sum+=weight;
            bucket.peak=Math.max(bucket.peak,weight);
            bucket.x+=Math.cos(angle)*weight;
            bucket.y+=Math.sin(angle)*weight;
        }
        if (!colored) return paletteFromHues(220,220,260,18);

        const neighbors = i => [(i+35)%36,i,(i+1)%36];
        const area = [...ambient].map((_,i)=>neighbors(i).reduce((sum,j)=>sum+ambient[j],0));
        const ambientHue=area.indexOf(Math.max(...area))*10;
        const candidates=vivid.map((_,i)=>{
            const group=neighbors(i).map(j=>vivid[j]);
            const count=group.reduce((sum,b)=>sum+b.count,0);
            const x=group.reduce((sum,b)=>sum+b.x,0);
            const y=group.reduce((sum,b)=>sum+b.y,0);
            const hue=normalize(Math.round(Math.atan2(y,x)*180/Math.PI));
            const mean=count ? group.reduce((sum,b)=>sum+b.sum,0)/count : 0;
            const peak=Math.max(...group.map(b=>b.peak));
            return {hue,count,score:(.65*mean+.35*peak)};
        }).filter(c=>c.count>=Math.max(8,colored*.0015) && c.count<=colored*.22
            && distance(c.hue,ambientHue)>=35).sort((a,b)=>b.score-a.score);
        const popHue=candidates[0]?.hue ?? ambientHue;
        const secondaryHue=candidates.find(c=>distance(c.hue,popHue)>=35)?.hue ?? ambientHue;
        return paletteFromHues(ambientHue,popHue,secondaryHue,85);
    }

    function writePalette(palette) {
        for (const [name,value] of Object.entries(palette)) variable(name,value);
    }

    function applyAccent(preset) {
        const light = !config.autoAccent && preset.isLight === true;
        const wasLight = root.hasAttribute('data-cct-light');
        root.toggleAttribute('data-cct-light', light);
        variable('text', config.autoAccent ? '#f8fafc' : preset.textColor);
        if (!config.autoAccent) {
            writePalette({
                primary: preset.primary,
                secondary: preset.secondary,
                inner: preset.borderColor,
                divider: preset.headerBorder || ('color-mix(in srgb,' + preset.borderColor + ' 65%,transparent)'),
                sidebar: preset.sidebarBg,
                card: preset.inputCardBg,
                frame: preset.frameBg || ('linear-gradient(135deg,' + preset.primary + ' 0%,' + preset.secondary + ' 52%,' + preset.primary + ' 100%)'),
                panel: preset.modalBg,
                glow: preset.glow,
                'secondary-glow': preset.secondaryGlow || preset.glow
            });
            return;
        }
        if (accentCache?.palette) {
            writePalette(accentCache.palette);
            return;
        }
        // Keep the displayed palette while a new wallpaper is being decoded.
        if (wasLight || !root.style.getPropertyValue('--cct-panel')) writePalette(paletteFromHues(220,220,260,18));
        if (!currentUrl || accentCache) return;
        const request=accentCache={url:currentUrl};
        const source=new Image();
        source.onload=()=>{
            if (accentCache!==request) return;
            request.palette=extractAccentPalette(source);
            if (config.autoAccent) writePalette(request.palette);
        };
        source.onerror=()=>{
            if (accentCache===request) accentCache=undefined;
        };
        source.src=request.url;
    }

    function paint(){
        root.dataset.cctReply = config.replyFrame;
        const p=presets[config.preset];

        variable('dim',String(config.dimming/100));
        variable('reply-alpha',(Number.isFinite(config.replyOpacity)?config.replyOpacity:52)+'%');
        variable('ornament','url("'+(icons[p.sticker]||'')+'")');variable('corner','url("'+(icons[p.cornerSvg]||'')+'")');
        applyAccent(p);
    }
    function send(op,next){
        if(pending)return;
        pending=true;
        clearTimeout(blurTimer);
        clearTimeout(resizeTimer);
        ++wallpaperRequest;
        status.textContent='Đang lưu…';
        const action=op==='setEnabled' ? {op,enabled:!config.enabled,viewport:viewport()} : {op,config:next};
        window.codexThemeActionV2(JSON.stringify(action));
    }
    function save(diff){send('save',{...config,...diff})}
    function toggleTheme(){
        if (pending) { queuedToggle=!queuedToggle; return; }
        send('setEnabled');
    }
    function onShortcut(event){
        if (!event.isTrusted || event.isComposing || event.code!=='KeyT' || !event.ctrlKey ||
            !event.altKey || event.shiftKey || event.metaKey || event.getModifierState('AltGraph')) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        if (!event.repeat) toggleTheme();
    }
    function moveImage(step) {
        const album = albums.find(item => item.path === config.album);
        const total = album?.files.length || 0;
        if (total > 1) save({index: (config.index + total + step) % total});
    }
    function button(parent, text, action) {
        const el = node('button', text);
        el.type = 'button';
        el.onclick = event => { if (event.isTrusted) action(); };
        parent.append(el);
        return el;
    }
    function part(parent, tag, className, text) {
        const el = node(tag, text);
        el.className = className;
        parent.append(el);
        return el;
    }
    function section(body, title) {
        const card = part(body, 'section', 'studio-card');
        const heading = part(card, 'div', 'studio-heading');
        part(heading, 'h3', '', title);
        return {card, heading};
    }
    function switchControl(row, labelId, enabled, action) {
        const toggle=button(row,'',action);
        toggle.className='studio-switch';
        toggle.setAttribute('role','switch');
        toggle.setAttribute('aria-labelledby',labelId);
        toggle.setAttribute('aria-checked',String(enabled));
        part(toggle,'span','',enabled ? 'Đang bật' : 'Đang tắt');
        part(toggle,'span','studio-track').setAttribute('aria-hidden','true');
        return toggle;
    }
    function render() {
        const scroll = dialog.querySelector('.studio-body')?.scrollTop || 0;
        const focusIndex = [...dialog.querySelectorAll('button,input')].indexOf(doc.activeElement);
        dialog.replaceChildren();
        dialog.setAttribute('aria-labelledby', 'cct-title');
        const header = part(dialog, 'header', 'studio-head');
        part(header, 'h2', '', '✧ Custom Theme Studio').id = 'cct-title';
        part(header, 'span', 'studio-pill', config.enabled ? config.preset : 'Mặc định');
        const close = button(header, '✕', () => dialog.close());
        close.className = 'studio-close';
        close.setAttribute('aria-label', 'Đóng');
        const body = part(dialog, 'div', 'studio-body');
        const power=part(body,'section','studio-card studio-row studio-power');
        const caption=part(power,'div','');
        part(caption,'strong','','Giao diện tùy chỉnh').id='cct-power-label';
        const keys=part(caption,'p','','Phím tắt ');
        part(keys,'kbd','','Ctrl + Alt + T');
        const master=switchControl(power,'cct-power-label',config.enabled,toggleTheme);
        master.id='cct-power';
        master.setAttribute('aria-keyshortcuts','Control+Alt+T');
        if (config.enabled) renderOptions(body);
        else part(body,'p','studio-paused','Đang dùng giao diện gốc của Codex. Ảnh nền và các tùy chỉnh của bạn đã được lưu.');
        const footer = part(dialog,'footer','studio-footer');
        if (config.enabled) renderFiles(footer);
        footer.append(status);
        button(footer,'Đóng',()=>dialog.close()).className='studio-done';
        body.scrollTop=scroll;
        if (dialog.open && focusIndex>=0)
            (dialog.querySelectorAll('button,input')[focusIndex] || master).focus({preventScroll:true});
    }
    function renderOptions(body) {
        const appearance = section(body, 'Giao diện & độ tối').card;
        const caption = part(appearance, 'div', 'studio-row');
        const label = part(caption, 'label', '', 'Độ tối nền');
        label.htmlFor = 'cct-dimming';
        const percent = part(caption, 'span', 'studio-percent');
        const dim = part(appearance, 'input', 'studio-range');
        dim.type = 'range';
        dim.id = label.htmlFor;
        dim.min = '0'; dim.max = '100'; dim.value = config.dimming;
        function preview() {
            percent.textContent = dim.value + '%';
            dim.setAttribute('aria-valuetext', percent.textContent);
            dim.style.setProperty('--fill', percent.textContent);
            variable('dim', String(Number(dim.value) / 100));
        }
        preview();
        dim.oninput = preview;
        dim.onchange = event => { if (event.isTrusted) save({dimming: Number(dim.value)}); };
        const blurCaption = part(appearance, 'div', 'studio-row');
        const blurLabel = part(blurCaption, 'label', '', 'Độ mờ nền tab khác');
        blurLabel.htmlFor = 'cct-tab-blur';
        const blurBadge = part(blurCaption, 'span', 'studio-percent');
        const blur = part(appearance, 'input', 'studio-range');
        blur.type = 'range';
        blur.id = blurLabel.htmlFor;
        blur.min = '0'; blur.max = '20'; blur.step = '1'; blur.value = config.tabBlur;
        const hint = part(appearance, 'p', 'studio-blur-hint', 'Áp dụng ngoài Home. Ảnh được làm mờ sẵn, giữ Zero Live Blur.');
        hint.id = 'cct-tab-blur-hint';
        blur.setAttribute('aria-describedby', hint.id);
        function showBlurValue() {
            blurBadge.textContent = Number(blur.value) ? blur.value + 'px' : 'Tắt';
            blur.setAttribute('aria-valuetext', blurBadge.textContent);
            blur.style.setProperty('--fill', (Number(blur.value)*5)+'%');
        }
        showBlurValue();
        blur.oninput = () => {
            showBlurValue();
            clearTimeout(blurTimer);
            blurTimer = setTimeout(() => { if (!pending) requestWallpaper(Number(blur.value)); },100);
        };
        blur.onchange = event => { if (event.isTrusted) save({tabBlur:Number(blur.value)}); };
        const accent = part(appearance, 'div', 'studio-row studio-accent');
        const copy = part(accent, 'div', '');
        part(copy, 'strong', '', 'Tự pha màu theo ảnh').id = 'cct-accent-label';
        part(copy, 'p', '', 'Lấy màu nhấn từ ảnh nền đang hiển thị.');
        switchControl(accent,'cct-accent-label',config.autoAccent,()=>save({autoAccent:!config.autoAccent}));
        const replyFrame = part(appearance, 'div', 'studio-reply-frame');
        const replyLabel = part(replyFrame, 'span', 'studio-reply-label', 'Khung câu trả lời');
        replyLabel.id = 'cct-reply-frame-label';
        const choices = part(replyFrame, 'div', 'studio-reply-options');
        choices.setAttribute('role', 'group');
        choices.setAttribute('aria-labelledby', replyLabel.id);
        for (const [mode, label] of [
            ['bubble','Giống câu hỏi'], ['none','Không khung']
        ]) {
            const choice = button(choices, label, () => {
                if (pending || mode === config.replyFrame) return;
                root.dataset.cctReply = mode;
                replyOp.disabled = mode === 'none';
                for (const other of choices.children) other.setAttribute('aria-pressed', String(other === choice));
                save({replyFrame:mode});
            });
            choice.setAttribute('aria-pressed', String(config.replyFrame === mode));
        }
        const replyOpCaption = part(replyFrame, 'div', 'studio-row studio-reply-opacity');
        const replyOpLabel = part(replyOpCaption, 'label', '', 'Độ đậm khung câu trả lời');
        replyOpLabel.htmlFor = 'cct-reply-opacity';
        const replyOpBadge = part(replyOpCaption, 'span', 'studio-percent');
        const replyOp = part(replyFrame, 'input', 'studio-range');
        replyOp.type = 'range';
        replyOp.id = replyOpLabel.htmlFor;
        replyOp.min = '0'; replyOp.max = '100'; replyOp.step = '1';
        replyOp.value = String(Number.isFinite(config.replyOpacity) ? config.replyOpacity : 52);
        replyOp.disabled = config.replyFrame === 'none';
        function showReplyOpacity() {
            replyOpBadge.textContent = replyOp.value + '%';
            replyOp.setAttribute('aria-valuetext', replyOpBadge.textContent);
            replyOp.style.setProperty('--fill', replyOpBadge.textContent);
            variable('reply-alpha', replyOpBadge.textContent);
        }
        showReplyOpacity();
        replyOp.oninput = showReplyOpacity;
        replyOp.onchange = event => { if (event.isTrusted) save({replyOpacity: Number(replyOp.value)}); };
        const presetSection = section(body,'Chọn preset').card;
        if (config.autoAccent)
            part(presetSection,'p','studio-preset-hint','Chọn Preset sẽ tắt Tự pha màu theo ảnh và áp dụng bảng màu của Preset.');
        const presetGrid = part(presetSection,'div','studio-presets');
        for (const [name, palette] of Object.entries(presets)) {
            const selected = name === config.preset;
            const tile = button(presetGrid, '', () => save({preset:name,autoAccent:false}));
            tile.setAttribute('aria-pressed', String(selected));
            const swatches = part(tile,'span','studio-swatches');
            for (const color of [palette.primary,palette.secondary]) {
                part(swatches,'i','').style.backgroundColor = color;
            }
            part(tile,'span','',name);
            if (selected) part(tile,'span','studio-check','✓').setAttribute('aria-hidden','true');
        }
        const gallery = section(body,'Folder Wallpaper Albums');
        button(gallery.heading,'+ Thêm thư mục',()=>send('folder')).className = 'studio-add';
        const albumGrid = part(gallery.card,'div','studio-albums');
        for (const a of albums) {
            const tile = button(albumGrid,'',()=>save({album:a.path,index:0}));
            tile.disabled = !a.files.length;
            tile.setAttribute('aria-pressed',String(a.path === config.album));
            part(tile,'span','studio-name',a.name);
            part(tile,'small','',a.files.length+' ảnh');
        }
        const files = albums.find(a=>a.path === config.album)?.files || [];
        const player = part(gallery.card,'div','studio-player');
        const fileName = files[config.index] || 'Album trống';
        part(player,'span','studio-name',fileName).title = fileName;
        part(player,'small','',files.length ? (config.index+1)+'/'+files.length : '0/0');
        button(player,'⏮ Trước',()=>moveImage(-1)).disabled = files.length<2;
        button(player,'⏭ Tiếp',()=>moveImage(1)).disabled = files.length<2;
    }
    function renderFiles(footer) {
        const actions = part(footer,'div','studio-actions');
        button(actions,'Xuất JSON',()=>send('export'));
        const file = node('input');
        file.type='file'; file.accept='.json,application/json'; file.hidden=true;
        file.onchange=async event=>{
            if (!event.isTrusted || !file.files[0]) return;
            try { send('import',JSON.parse(await file.files[0].text())); }
            catch { status.textContent='JSON không hợp lệ'; }
            file.value='';
        };
        actions.append(file);
        button(actions,'Nhập JSON',()=>file.click());
    }
    const openStudio=button(bar,'✧  Custom theme',()=>{render();dialog.showModal()});
    openStudio.title='Custom Theme Studio · Ctrl + Alt + T';
    const nextImage=button(bar,'⏭',()=>moveImage(1));
    nextImage.title='Ảnh tiếp theo';
    doc.body.append(dialog);
    const mount=preflight=>mountThemeShell(doc,bar,dialog,render,defaults,custom,verify,preflight);

    // Leave only the entry point and shortcut. The normal daemon heartbeat
    // also restores the entry if Codex replaced its sidebar while paused.
    function attachEntry(retries=0) {
        if (config.enabled || bar.isConnected) return;
        const nav=doc.querySelector(defaults.sidebar.join(',')) ||
            doc.querySelector(defaults.navigation.join(','))?.closest('aside,nav,[data-sidebar-flat]');
        if (nav) nav.prepend(bar);
        else if (retries) entryTimer=setTimeout(()=>attachEntry(retries-1),750);
    }
    function releaseTheme() {
        styleGuard.disconnect();
        clearTimeout(entryTimer);
        clearTimeout(blurTimer);
        clearTimeout(resizeTimer);
        window.removeEventListener('resize',scheduleResize);
        ++wallpaperRequest;
        delete window.__codexWallpaperReply;
        unmountShell?.();
        unmountShell=undefined;
        if (currentUrl) URL.revokeObjectURL(currentUrl);
        currentUrl=currentPath=accentCache=undefined;
        setSoftWallpaper(null,0);
        for (const key of [...root.style]) if (key.startsWith('--cct-')) root.style.removeProperty(key);
        delete root.dataset.cctLight;
        delete root.dataset.cctReply;
        delete root.dataset.cct;
    }
    function setMode(image,preflight=false) {
        bar.dataset.themeState=config.enabled ? 'on' : 'off';
        nextImage.disabled=!config.enabled;
        if (!config.enabled) {
            releaseTheme();
            attachEntry(12);
            return;
        }
        clearTimeout(entryTimer);
        restoreStyle();
        styleGuard.observe(mountedHead,{childList:true});
        styleGuard.observe(root,{attributes:true,attributeFilter:['data-cct']});
        window.addEventListener('resize',scheduleResize);
        if (image) showWallpaper(image,config.tabBlur);
        paint();
        unmountShell=mount(preflight);
    }
    window.__codexThemeReply=result=>{
        pending=false;
        status.textContent=result.error||result.message||'';
        if (result.config) {
            const transition=config.enabled!==result.config.enabled;
            config=result.config;
            albums=result.albums;
            if (transition) setMode(result.image);
            else if (config.enabled) {
                if (result.image) showWallpaper(result.image,config.tabBlur);
                paint();
            }
        } else if (result.error && config.enabled) {
            paint();
        }
        if (config.enabled) {
            if (softBlur!==config.tabBlur) requestWallpaper(config.tabBlur);
            scheduleResize();
        }
        if(dialog.open)render();
        if (queuedToggle) { queuedToggle=false; toggleTheme(); }
    };
    setMode(window.__CODEX_INITIAL_GALLERY__,upgraded);
    delete window.__CODEX_INITIAL_GALLERY__;
    window.addEventListener('keydown',onShortcut,true);
    window.__cctRefresh=(sheet,groups)=>{
        if (doc.body!==mountedBody || doc.head!==mountedHead || root!==doc.documentElement) return false;
        restoreStyle();
        if (!dialog.isConnected) mountedBody.append(dialog);
        if (typeof sheet==='string' && style.textContent!==sheet) style.textContent=sheet;
        if (groups!==undefined) custom=groups;
        if (!config.enabled) attachEntry();
        else if (groups!==undefined || !root.dataset.cctRoute ||
            (bar.isConnected && !bar.parentElement?.hasAttribute('data-cct-sidebar'))) {
            unmountShell();
            unmountShell=mount(true);
        }
        return !!style.sheet && !style.sheet.disabled && style.sheet.cssRules.length>0;
    };
    window.__disposeCodexTheme=()=>{
        delete window.__cctRefresh;
        delete window.__codexThemeReply;
        window.removeEventListener('keydown',onShortcut,true);
        releaseTheme();
        for(const el of [style,bar,dialog])el.remove();
    };

}
