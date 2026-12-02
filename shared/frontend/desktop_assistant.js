/* Main-renderer driver. No signal enters the __WUWA_PLATFORM__ input queue. */
function resolveBalanceAutoClick(settings,balance) {
  if(!settings.auto_click_balance||!Number.isFinite(balance))return null;
  if(balance<settings.auto_click_below)return true;
  if(balance>settings.auto_click_above)return false;
  return null;
}

function createDesktopAssistant({ref, window, atlas, displayName=(type,name)=>name, officialSettings}) {
  const VERSION='1.4.2-beta.1', updateRequired=ref(false);
  const DISMISSED_UPDATE_KEY='wuwatappo-dismissed-update-v1',COMMUNITY_CHECK_INTERVAL_MS=8*3600*1000;
  const state=ref({settings:__WUWA_ASSISTANT_DEFAULTS__});
  const request=(action,body={})=>atlas.request('/assistant/'+action,body);
  let officialAutoDisabling=false;
  function officialRandomEmoteProbability(){
    let raw=null;
    try{if(typeof officialSettings==='function')raw=officialSettings();}catch{}
    if(!raw||typeof raw!=='object'){
      try{raw=JSON.parse(window.localStorage?.getItem('wuwatappo-settings')||'{}');}catch{raw=null;}
    }
    const prob=Number(raw?.randomEmoteProbability);
    return Number.isFinite(prob)?Math.max(0,Math.min(100,prob)):0;
  }
  function syncOfficialEmoteExclusion(){
    if(officialRandomEmoteProbability()<=0)return false;
    emoteStats.reason='official-enabled';
    if(state.value.settings?.auto_emote===true&&!officialAutoDisabling){
      officialAutoDisabling=true;
      request('configure',{settings:{auto_emote:false}}).then(v=>{if(v)state.value=v;}).catch(()=>{}).finally(()=>{officialAutoDisabling=false;});
    }
    return true;
  }
  const ready=atlas.ready.then(()=>request('state')).then(v=>{state.value=v;updateRequired.value=!!v.update_required;syncOfficialEmoteExclusion();});
  let started=false,disposed=false,timer=null,mainDependencies=null,sent=0,confirmed=0,lastObserve=0,balancePaused=false,balancePolicyActive=false;
  let dashboard=null,updateDialog=null,autoSide=null,autoUntil=0,flushing=null,globalKeyHandler=null;
  const readyButtons=new Map(),retryAfter=new Map();
  const clickSamples=[];
  let pendingEmoteDeltas={};
  function currentApm(now=Date.now()){
    while(clickSamples.length&&now-clickSamples[0].ts>=60000)clickSamples.shift();
    let total=0;for(const sample of clickSamples)total+=sample.delta;
    return total;
  }
  function recordEmoteDelta(item){
    const raw=String(displayName('emote',item?.name)||item?.name||'').replace(/\.(png|webp|gif|jpe?g)$/i,'').trim();
    if(!raw)return;
    pendingEmoteDeltas[raw]=(pendingEmoteDeltas[raw]||0)+1;
  }
  function drainEmoteDeltas(){
    const keys=Object.keys(pendingEmoteDeltas);
    if(!keys.length)return null;
    const out={...pendingEmoteDeltas};pendingEmoteDeltas={};
    return out;
  }
  function activeCharacterName(){
    const ch=atlas?.viewUser?.(atlas?.officialUser?.value)?.character;
    if(!ch?.name)return '';
    return String(displayName('character_skin',ch.name)||ch.name||'').replace(/\.(png|webp|gif|jpe?g)$/i,'').trim();
  }
  // 打字/点击自动表情：跟随桌宠真实的 localClickCount 递增计数触发（可选±40%随机或固定间隔），
  // 不探测其他应用的焦点，不申请辅助功能权限；自动点击（F24）同步屏蔽且发完表情后短暂停避。
  const emoteStats={clicks:0,sent:0,remaining:0,reason:'waiting-input',slots:[]};
  let virtualClicking=false,emoteYieldUntil=0,lastEmoteAt=0,emoteTargetBase=0,emoteTargetRandom=null,emoteRemaining=0;
  function rollEmoteTarget(interval,random=true){
    const base=Math.max(1,Math.min(1000,Math.round(Number(interval)||25)));
    if(!random||base<=1)return base;
    const low=Math.max(1,Math.round(base*0.6)),high=Math.max(low,Math.round(base*1.4));
    return low+Math.floor(Math.random()*(high-low+1));
  }
  function syncEmoteTarget(){
    const base=Math.max(1,Math.min(1000,Math.round(Number(state.value.settings?.auto_emote_interval)||25)));
    const rnd=state.value.settings?.auto_emote_random!==false;
    if(emoteTargetBase!==base||emoteTargetRandom!==rnd||emoteRemaining<=0){
      emoteTargetBase=base;
      emoteTargetRandom=rnd;
      emoteRemaining=rollEmoteTarget(base,rnd);
      emoteStats.remaining=emoteRemaining;
    }
  }
  function slotLabels(){
    const list=mainDependencies?.emotes?.()||[];
    return Array.from({length:5},(_,i)=>{
      const x=list[i];
      if(!x?.id||!x?.src)return '';
      return String(displayName('emote',x.name)||x.name||'').replace(/\.(png|webp|gif|jpe?g)$/i,'');
    });
  }
  function currentEmoteSnapshot(){
    emoteStats.slots=slotLabels();
    return {...emoteStats,slots:[...emoteStats.slots]};
  }
  function sendEmoteSlot(index){
    const item=(mainDependencies?.emotes?.()||[])[Number(index)];
    if(!item?.id||!item?.src)return false;
    if(mainDependencies?.blocked?.())return false;
    emoteYieldUntil=Date.now()+350;
    mainDependencies.sendEmote(item);emoteStats.sent++;emoteStats.reason='hotkey';
    recordEmoteDelta(item);
    return true;
  }
  function userClick(step=1){
    if(virtualClicking||!started||disposed)return;
    const delta=Math.max(1,Math.round(Number(step)||1));
    clickSamples.push({ts:Date.now(),delta});
    emoteStats.clicks+=delta;
    if(syncOfficialEmoteExclusion())return;
    const s=state.value.settings||{};
    if(!s.auto_emote||updateRequired.value||mainDependencies?.blocked?.())return;
    const all=(mainDependencies.emotes?.()||[]).slice(0,5);
    if(!all.some(x=>x?.id&&x?.src)){emoteStats.reason='no-selection';return;}
    const mask=(Number(s.auto_emote_slots)||31)&31||31;
    const candidates=all.filter((x,i)=>(mask&(1<<i))&&x?.id&&x?.src);
    if(!candidates.length){emoteStats.reason='slot-empty';return;}
    syncEmoteTarget();
    emoteRemaining=Math.max(0,emoteRemaining-delta);
    emoteStats.remaining=emoteRemaining;
    if(emoteRemaining>0){
      if(emoteStats.reason!=='sent')emoteStats.reason='ready';
      return;
    }
    emoteRemaining=rollEmoteTarget(s.auto_emote_interval,s.auto_emote_random!==false);
    emoteStats.remaining=emoteRemaining;
    const now=Date.now();
    if((Number(s.auto_emote_interval)||25)>1&&now-lastEmoteAt<150)return;
    const chosen=candidates[Math.floor(Math.random()*candidates.length)];
    lastEmoteAt=now;
    emoteYieldUntil=now+350;
    mainDependencies.sendEmote(chosen);
    emoteStats.sent++;
    emoteStats.reason='sent';
    recordEmoteDelta(chosen);
  }
  const OUTBOX='wuwatappo-confirmed-rewards-v2';
  let outbox=[];
  try{outbox=JSON.parse(window.localStorage?.getItem(OUTBOX)||'[]');if(!Array.isArray(outbox))outbox=[];}catch{}
  function saveOutbox(){try{window.localStorage?.setItem(OUTBOX,JSON.stringify(outbox));}catch{}}
  async function drainRewards(){
    while(outbox.length){
      try{await request('reward',{reward:outbox[0]});outbox.shift();saveOutbox();}
      catch(error){state.value={...state.value,history_error:'奖励记录待补存：'+error.message};return;}
    }
  }
  function beginChest(side){
    const source=autoSide===side&&Date.now()<autoUntil?'automatic':'manual';autoSide=null;
    return {id:window.crypto?.randomUUID?.()||Date.now()+'-'+Math.random().toString(36).slice(2),side,source};
  }
  function chestSucceeded(attempt,result){
    try{
      if(!result?.asset_name||!result.asset_type||!(Number(result.click_consume)>0))return;
      const reward={...attempt,confirmed:true,asset_id:result.asset_id,asset_type:result.asset_type,
        asset_name:String(result.asset_name),name:displayName(result.asset_type,result.asset_name),
        rarity:String(result.rarity_type||''),cost:Number(result.click_consume)};
      outbox.push(reward);saveOutbox();
    }catch(error){console.warn('[assistant] reward history pending',error);}
  }
  function observation(d){
    const ch=activeCharacterName();
    return {total:Number(d.total()),balance:Number(d.balance()),account:d.account(),
      logged_in:!!d.loggedIn(),chests:d.chests?.()||{},emote:currentEmoteSnapshot(),balance_paused:balancePaused,
      apm:currentApm(),...(ch?{active_character:ch}:{})};
  }
  async function flush(){
    if(!mainDependencies)return;
    if(flushing)return flushing;
    flushing=(async()=>{
      await mainDependencies.persistOriginal?.();
      const deltas=drainEmoteDeltas();
      const body={...observation(mainDependencies),flush:true,sent,confirmed,...(deltas?{emote_deltas:deltas}:{})};sent=confirmed=0;
      await request('observe',body);await drainRewards();
    })().finally(()=>{flushing=null;});
    return flushing;
  }
  async function flushBeforeSwitch(){
    if(started)return flush();
    const value=await request('flush-request'),generation=value.flush_generation;
    for(let i=0;i<20;i++){
      await new Promise(resolve=>window.setTimeout(resolve,100));
      if((await request('state')).flush_done>=generation)return;
    }
  }
  function autoChest(d){
    const settings=state.value.settings;
    // Physical activity pauses virtual tapping only. This is an in-renderer
    // button click, so it needs no mouse movement, focus or OS input event.
    if(!settings.auto_chest||!d.loggedIn()||updateRequired.value||d.blocked()){readyButtons.clear();return;}
    for(const side of ['left','right']){
      const button=window.document.querySelector('.reward-anchor--'+side+' button.reward-btn'),now=Date.now();
      if(!button||button.disabled||!button.isConnected||button.getClientRects().length===0||
        Number(d.balance())<Math.max(settings.threshold,d.chestCost)){readyButtons.delete(side);continue;}
      if(!readyButtons.has(side))readyButtons.set(side,now);
      if(now-readyButtons.get(side)<2000||now<(retryAfter.get(side)||0))continue;
      retryAfter.set(side,now+30000);readyButtons.delete(side);autoSide=side;autoUntil=now+1000;
      button.click();break;
    }
  }
  function showRequiredUpdate(result){
    updateRequired.value=result.required===true;
    if(!updateRequired.value)return;
    if(updateDialog){updateDialog.update(result);return;}
    updateDialog=createAssistantUpdateGate({window,result,
      retry:async()=>{const r=await atlas.request('/update/check',{});showRequiredUpdate(r);return r;},
      install:async()=>atlas.request('/update/install',{}),
      quit:async()=>{if(started){await flush();await mainDependencies.quit();}else await request('quit');}});
  }
  async function startMain(d){
    if(started)return;started=true;mainDependencies=d;
    await ready;state.value=await request('renderer-start');
    syncEmoteTarget();
    const heldAlt=new Set();
    let lastHotkeyAt=0,lastHotkeySlot=-1;
    function fireHotkeySlot(slot){
      const now=Date.now();
      if(slot===lastHotkeySlot&&now-lastHotkeyAt<120)return false;
      if(!sendEmoteSlot(slot))return false;
      lastHotkeySlot=slot;lastHotkeyAt=now;
      return true;
    }
    const isAltKey=key=>key==='AltLeft'||key==='AltRight'||key==='Alt'||key==='AltGr';
    globalKeyHandler=(key,pressed)=>{
      const k=String(key||'');
      if(isAltKey(k)){
        if(pressed)heldAlt.add(k);else heldAlt.delete(k);
        return false;
      }
      if(!pressed||disposed||!state.value.settings?.emote_hotkeys||!heldAlt.size)return false;
      const match=/^(?:Digit|Numpad|Num|Kp)?([1-5])$/.exec(k);
      if(!match)return false;
      return fireHotkeySlot(Number(match[1])-1);
    };
    const onEmoteHotkey=event=>{
      if(!event.altKey)heldAlt.clear();
      if(!state.value.settings?.emote_hotkeys||event.repeat||!event.altKey)return;
      const match=/^(?:Digit|Numpad)([1-5])$/.exec(String(event.code||''));
      if(!match)return;
      if(fireHotkeySlot(Number(match[1])-1)){event.preventDefault();event.stopPropagation();}
    };
    const onEmoteKeyup=event=>{if(!event?.altKey)heldAlt.clear();};
    const onWindowBlur=()=>heldAlt.clear();
    window.addEventListener?.('keydown',onEmoteHotkey,true);
    window.addEventListener?.('keyup',onEmoteKeyup,true);
    window.addEventListener?.('blur',onWindowBlur);
    const stopClickWatch=d.listenClicks?.(n=>userClick(n));
    async function loop(){
      if(disposed)return;
      let delay=1000;
      try{
        const settings=state.value.settings||{};
        if(!settings.enabled||!settings.auto_click_balance){balancePolicyActive=false;balancePaused=false;}
        else if(typeof d.loggedIn==='function'&&!d.loggedIn()){balancePolicyActive=false;balancePaused=true;}
        else{
          const nextSignal=resolveBalanceAutoClick(settings,Number(d.balance()));
          if(!balancePolicyActive){
            balancePolicyActive=true;
            balancePaused=nextSignal!==true;
          }else if(nextSignal===false)balancePaused=true;
          else if(nextSignal===true)balancePaused=false;
        }
        syncOfficialEmoteExclusion();
        const now=Date.now(),deltas=drainEmoteDeltas(),ch=activeCharacterName();
        const body={sent,confirmed,emote:currentEmoteSnapshot(),balance_paused:balancePaused,apm:currentApm(),...(ch?{active_character:ch}:{}),...(deltas?{emote_deltas:deltas}:{})};sent=confirmed=0;
        if(now-lastObserve>=1000){Object.assign(body,observation(d));lastObserve=now;await drainRewards();}
        const result=await request('tick',body);state.value={...state.value,...result};
        syncEmoteTarget();
        if(result.update_required&&!updateRequired.value)showRequiredUpdate(await atlas.request('/update/status',{}));
        if(result.flush_generation){await flush();await request('flush-ack',{generation:result.flush_generation});}
        if(result.quit){try{await flush();}catch{}await d.quit();return;}
        if(typeof result.open_settings==='string')await d.openView?.(result.open_settings);
        else if(result.open_settings)await d.openSettings?.();
        if(result.settings?.enabled&&!balancePaused&&!updateRequired.value)delay=50;
        if(result.allowed&&!balancePaused&&!updateRequired.value&&!d.blocked()&&Date.now()>=emoteYieldUntil){
          const before=Number(d.total());
          virtualClicking=true;
          try{d.press('F24');}finally{try{d.release('F24');}finally{virtualClicking=false;}}
          sent=1;confirmed=Number(d.total())>before?1:0;
        }
        autoChest(d);
      }catch(error){state.value={...state.value,error:String(error.message||error)};delay=1500;}
      timer=window.setTimeout(loop,delay);
    }
    timer=window.setTimeout(loop,1000);
    const readDismissedUpdate=()=>{try{return window.localStorage?.getItem(DISMISSED_UPDATE_KEY)||'';}catch{return '';}};
    const syncHitRegion=()=>{try{window.__WUWA_SYNC_HIT_REGION__?.({updateNativeInput:false});}catch{}};
    function removeSoftUpdate(){
      try{window.document?.querySelector?.('.wt-soft-update')?.remove();}catch{}
      syncHitRegion();
    }
    function showSoftUpdateNotice(result){
      const doc=window.document;
      if(!doc?.createElement||!doc?.body)return;
      removeSoftUpdate();
      const latest=String(result?.latest||''),current=String(result?.current||VERSION),notice=doc.createElement('div');
      notice.className='wt-soft-update';
      notice.setAttribute?.('data-wuwa-interactive','1');
      notice.style.cssText='position:fixed;right:16px;bottom:16px;z-index:2147483647;max-width:320px;padding:12px 14px;border-radius:12px;background:#1f232b;color:#f3f4f6;box-shadow:0 8px 28px rgba(0,0,0,.45);font:13px/1.5 system-ui,sans-serif;display:flex;flex-direction:column;gap:8px;';
      const text=doc.createElement('div');
      text.textContent=latest?(`发现新版本：当前 ${current} → 最新 ${latest}`):'发现新版本';
      const actions=doc.createElement('div');
      actions.style.cssText='display:flex;gap:8px;justify-content:flex-end;';
      const makeButton=(label,onClick)=>{
        const button=doc.createElement('button');
        button.type='button';button.textContent=label;
        button.style.cssText='padding:4px 10px;border-radius:8px;border:1px solid rgba(255,255,255,.22);background:transparent;color:inherit;cursor:pointer;font:inherit;';
        button.onclick=onClick;
        actions.append(button);
      };
      makeButton('查看更新',()=>{removeSoftUpdate();Promise.resolve(openPanel('update')).catch(()=>{});});
      makeButton('忽略此版本',()=>{try{window.localStorage?.setItem(DISMISSED_UPDATE_KEY,latest);}catch{}removeSoftUpdate();});
      makeButton('稍后',()=>{removeSoftUpdate();});
      notice.append(text,actions);doc.body.append(notice);
      if(typeof window.requestAnimationFrame==='function')window.requestAnimationFrame(syncHitRegion);else syncHitRegion();
    }
    async function checkCommunityUpdate(){
      if(disposed||updateRequired.value)return;
      try{
        const r=await atlas.request('/community/update-check',{force:false});
        if(disposed||updateRequired.value||!r?.updateAvailable||!r.latest)return;
        if(readDismissedUpdate()===String(r.latest))return;
        showSoftUpdateNotice(r);
      }catch{}
    }
    const updateKickoff=window.setTimeout(checkCommunityUpdate,15000);
    const updateTimer=window.setInterval(checkCommunityUpdate,COMMUNITY_CHECK_INTERVAL_MS);
    await atlas.request('/update/healthy',{version:VERSION});
    let observedRoom=null;
    d.listenRoom(async(code,host)=>{const new_visit=String(code||'')!==observedRoom;observedRoom=String(code||'');if(code)await request('room',{code,host,new_visit});});
    await d.listenJoin(async code=>{if(!updateRequired.value)await d.join(code);});
    window.addEventListener('pagehide',()=>{disposed=true;heldAlt.clear();globalKeyHandler=null;window.clearTimeout(timer);window.clearTimeout(updateKickoff);window.clearInterval(updateTimer);removeSoftUpdate();window.removeEventListener?.('keydown',onEmoteHotkey,true);window.removeEventListener?.('keyup',onEmoteKeyup,true);window.removeEventListener?.('blur',onWindowBlur);if(typeof stopClickWatch==='function')stopClickWatch();});
  }
  const CONSOLE_TAB_KEY='wuwatappo-console-tab-v1';
  const readLastTab=()=>{try{return window.localStorage?.getItem(CONSOLE_TAB_KEY)||'overview';}catch{return 'overview';}};
  const writeLastTab=next=>{try{if(next)window.localStorage?.setItem(CONSOLE_TAB_KEY,String(next));}catch{}};
  let lastTab=readLastTab(),requestedTab=lastTab;
  // 关面板时记下停在哪一页：右键「控制台」或重建面板窗口再打开时回到那一页，而不是永远回概览。
  function closePanel(){if(dashboard){const current=dashboard.currentTab?.();if(current){lastTab=current;requestedTab=current;writeLastTab(current);}}dashboard?.close();dashboard=null;}
  async function deleteRoom(code){await ready;return (await request('delete-room',{code})).rooms||[];}
  // 「控制台」在支持面板页签的壳里是面板的一页（联机下方、设置上方）；
  // 壳没提供就退回桌宠窗口内的浮层，两种都拿到同一套界面。
  async function openPanel(initialTab){
    // 浮层或内嵌控制台已经挂载时直接切页聚焦，别关了重建（重建会闪一下，或被重试事件清空刚挂好的页面）。
    if(dashboard&&typeof dashboard.showTab==='function'){
      dashboard.showTab(initialTab||dashboard.currentTab?.()||lastTab);
      dashboard.focus();
      return;
    }
    // 先关再取：面板正开着时，「当前页」比「上次关面板那页」更准。
    closePanel();
    const savedTab=readLastTab();
    if(savedTab)lastTab=savedTab;
    requestedTab=initialTab=initialTab||lastTab;
    writeLastTab(requestedTab);
    try { await ready; }
    catch (error) { console.warn('[console] 本地服务未就绪', error); }
    const openTab=window.__WUWA_OPEN_PANEL_TAB__;
    if(openTab){
      try{if(await openTab('console')!==false)return;}
      catch(error){console.warn('[console] panel tab unavailable',error);}
    }
    openFloating(initialTab);
  }
  function openFloating(initialTab){
    if(dashboard){dashboard.showTab(initialTab);dashboard.focus();return;}
    dashboard=createAssistantDashboard({window,version:VERSION,atlas,initialTab,
      getState:async()=>{const v=await request('state');state.value=v;return v;},
      configure:async changes=>{state.value=await request('configure',{settings:changes});syncEmoteTarget();return state.value;},
      reset:()=>request('reset'),join:code=>window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'local-assistant-join',payload:code}),
      favorite:(code,favorite)=>request('favorite',{code,favorite}),deleteRoom,
      setRoomNote:(code,note)=>request('room-note',{code,note}),
      getObsWidget:(theme='dark')=>atlas.request('/assistant/obs-widget',{theme}),
      officialRandomEmoteProbability,
      liveApm:()=>currentApm(),
      onTabChange:next=>{lastTab=next;requestedTab=next;writeLastTab(next);},onClose:()=>{dashboard=null;}});
  }
  // 面板「控制台」页挂载点：把同一套界面内嵌进去，不再叠一层浮层。
  async function mountConsole(mount){
    closePanel();
    try { await ready; }
    catch (error) { console.warn('[console] 本地服务未就绪', error); }
    // 这里不能拿"代数"判断该不该继续挂：官方面板每次切页都会触发 closePanel，
    // 而挂载和它是并发的，代数一旦对不上就永久放弃——「控制台」页会一直空着，
    // 表现为卡 loading，而且不会自己恢复。挂载点还连着 DOM，就说明用户仍在这一页。
    if (!mount?.isConnected) return;
    dashboard?.close();
    const initialTab=requestedTab||readLastTab();
    dashboard=createAssistantDashboard({window,version:VERSION,atlas,mount,initialTab,
      getState:async()=>{const v=await request('state');state.value=v;return v;},
      configure:async changes=>{state.value=await request('configure',{settings:changes});syncEmoteTarget();return state.value;},
      reset:()=>request('reset'),join:code=>window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'local-assistant-join',payload:code}),
      favorite:(code,favorite)=>request('favorite',{code,favorite}),deleteRoom,
      setRoomNote:(code,note)=>request('room-note',{code,note}),
      getObsWidget:(theme='dark')=>atlas.request('/assistant/obs-widget',{theme}),
      officialRandomEmoteProbability,
      liveApm:()=>currentApm(),
      onTabChange:next=>{lastTab=next;requestedTab=next;writeLastTab(next);},onClose:()=>{dashboard=null;}});
  }
  async function pollPolicy(){
    if(disposed)return;
    try{const result=await atlas.request('/update/status',{});showRequiredUpdate(result);}catch{}
    if(!disposed)window.setTimeout(pollPolicy,15000);
  }
  ready.then(pollPolicy).catch(()=>{});
  window.addEventListener('pagehide',()=>{disposed=true;closePanel();});
  return {ready,state,updateRequired,startMain,openPanel,mountConsole,closePanel,flush,flushBeforeSwitch,beginChest,chestSucceeded,
    userClick,sendEmoteSlot,onGlobalKey:(key,pressed)=>globalKeyHandler?.(key,pressed)||false,emoteStats,
    officialRandomEmoteProbability,liveApm:()=>currentApm()};
}
