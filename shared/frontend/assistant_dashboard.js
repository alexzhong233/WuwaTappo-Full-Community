/* DOM-only view; background ownership stays in the main pet renderer. */
function assistantUi(window) {
  const doc=window.document;
  if(!doc.getElementById('wt-assistant-style')){
    const style=doc.createElement('style');style.id='wt-assistant-style';
    style.textContent=`
    .wt-console,.wt-gate{--ink:#34322e;--muted:#8c857a;--line:#e9e4db;--gold:#b78643;--cream:#fff4dc;color:var(--ink);font:14px/1.6 "Segoe UI","Microsoft YaHei",sans-serif;text-align:left;letter-spacing:0;box-sizing:border-box;user-select:text}
    .wt-console *,.wt-gate *{box-sizing:border-box}
    .wt-console{position:fixed;inset:10px;z-index:2147483000;background:#f7f6f2;border:1px solid #e5dfd5;border-radius:20px;box-shadow:0 12px 50px #34261038;display:flex;flex-direction:column;overflow:hidden}
    .wt-console[data-embedded=true]{position:static;inset:auto;z-index:auto;background:transparent;border:0;border-radius:0;box-shadow:none;height:100%;min-height:0}
    .wt-console[data-embedded=true] header{padding:0 0 8px}.wt-console[data-embedded=true] nav{padding:0 0 10px}.wt-console[data-embedded=true] .wt-content{padding:12px 2px 16px}
    .wt-console h2,.wt-console h3,.wt-console p,.wt-gate h2,.wt-gate p{margin:0}
    .wt-console h2{font-size:24px;line-height:1.4;font-weight:750}.wt-console h3{font-size:14px;font-weight:700}
    .wt-console button,.wt-gate button{font:inherit;color:inherit;cursor:pointer;background:white;border:1px solid var(--line);border-radius:11px;padding:8px 16px;line-height:1.5;transition:background .15s;box-shadow:none;min-height:36px;outline-offset:3px}
    .wt-console button:hover,.wt-gate button:hover{background:#fff7e6;border-color:#dbb77b}.wt-console button:disabled,.wt-gate button:disabled{opacity:.5;cursor:default}
    .wt-console .wt-primary,.wt-gate .wt-primary{background:#efd8ac;border-color:#efd8ac;color:#654921;font-weight:650}
    .wt-console header{padding:20px 24px 10px}.wt-console .wt-eyebrow{font-size:10px;font-weight:700;letter-spacing:1.2px;color:#a08a6a;margin-bottom:5px}
    .wt-row{display:flex;align-items:center;gap:10px}.wt-between{justify-content:space-between}.wt-wrap{flex-wrap:wrap}.wt-muted{color:var(--muted);font-size:12px}
    .wt-console .wt-close{border:0;padding:2px 9px;background:transparent;font-size:25px;color:#82786b;min-height:32px}.wt-badge{font-size:11px;background:#e6eddd;color:#53683f;border-radius:20px;padding:3px 11px;white-space:nowrap}.wt-badge.paused{background:#ece8e0;color:#84745e}
    .wt-console nav{display:flex;gap:6px;padding:0 24px 12px;border-bottom:1px solid var(--line);overflow:auto;flex-shrink:0}.wt-console nav button{font-size:12px;border:0;background:transparent;white-space:nowrap;padding:7px 14px}.wt-console nav button.active{background:#ebe3d5;color:#745022;font-weight:650}
    .wt-content{padding:18px 24px 20px;overflow:auto;flex:1;min-height:0}.wt-card{border:1px solid var(--line);background:white;border-radius:15px;padding:16px;margin-bottom:14px}.wt-card.warm{background:#f0ece3}
    .wt-controls{margin-top:14px;display:flex;gap:10px;flex-wrap:wrap}.wt-controls button{min-width:100px}.wt-stats{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px}.wt-stat{padding:14px 16px}.wt-stat:first-child{background:var(--cream);border-color:#f0dfbe}.wt-number{font-size:29px;font-weight:750;line-height:1.5;font-variant-numeric:tabular-nums}.wt-label{color:var(--muted);font-size:11px}
    .wt-progress-grid{display:grid;grid-template-columns:1fr 1fr;gap:24px;margin-top:12px}.wt-track{height:6px;border-radius:10px;background:#eee9df;overflow:hidden;margin-top:7px}.wt-track span{display:block;height:100%;background:linear-gradient(90deg,#d9b574,#edcc87);border-radius:10px}
    .wt-speeds{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;margin-top:12px}.wt-console .wt-speed{text-align:left;background:#f8f7f4;padding:10px 14px}.wt-console .wt-speed.active{border-color:#d9af6f;background:#fff4df}.wt-speed strong{font-size:13px;display:block}.wt-speed span{font-size:11px;color:var(--muted)}
    .wt-log{display:flex;gap:12px;padding:10px 0;border-bottom:1px solid #f1eee8;align-items:center}.wt-log:last-child{border:0}.wt-log-icon{background:#fff2d8;border-radius:12px;width:40px;height:40px;flex-shrink:0;display:grid;place-items:center;font-size:20px}.wt-log-main{flex:1;min-width:0}.wt-log strong{font-size:13px;font-weight:600}.wt-rarity{font-size:10px;background:#f1e9f6;color:#8b60a0;border-radius:6px;padding:2px 7px}
    .wt-setting{padding:13px 0;display:flex;gap:20px;justify-content:space-between;align-items:center;border-bottom:1px solid #f2efe9}.wt-setting:last-child{border:0}
    .wt-slots{display:flex;flex-wrap:wrap;gap:6px;justify-content:flex-end;max-width:340px}.wt-console .wt-slot{font-size:12px;padding:5px 11px;min-height:30px;border-radius:9px;background:#f8f7f4}.wt-console .wt-slot.active{background:#efd8ac;border-color:#d9af6f;color:#654921;font-weight:650}
    .wt-console input[type=checkbox]{appearance:none;flex-shrink:0;width:38px;height:22px;background:#d7d3ca;border:0;border-radius:15px;position:relative;cursor:pointer}.wt-console input[type=checkbox]:after{content:'';display:block;background:white;box-shadow:0 1px 3px #0002;width:16px;height:16px;border-radius:50%;position:absolute;top:3px;left:3px;transition:transform .15s}.wt-console input[type=checkbox]:checked{background:#b8965a}.wt-console input[type=checkbox]:checked:after{transform:translateX(16px)}
    .wt-console input[type=number]{font:inherit;color:var(--ink);width:112px;border:1px solid var(--line);padding:6px 10px;border-radius:8px;background:#faf9f7}.wt-chart{display:flex;gap:14px;align-items:flex-end;height:180px;margin:20px 0 8px}.wt-column{flex:1;min-width:0;text-align:center;font-size:11px;color:var(--muted)}.wt-bar{margin:5px auto;background:#ddc292;border-radius:5px 5px 2px 2px;width:70%}.wt-empty{padding:28px 10px;text-align:center;color:var(--muted);font-size:12px}
    .wt-console footer{padding:10px 24px;border-top:1px solid var(--line);display:flex;justify-content:space-between;align-items:center;gap:12px;font-size:11px;color:var(--muted);background:#faf9f6;flex-shrink:0}.wt-console footer button{font-size:11px;padding:4px 10px;min-height:28px}.wt-notice{font-size:12px;color:#9c6c32;padding:6px 0;min-height:20px}
    .wt-transform-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px 14px;margin-top:12px}.wt-transform-field{display:grid;gap:5px;font-size:12px;color:var(--muted)}.wt-transform-field input{width:100%}
    .wt-synth-log{margin-top:10px;border-top:1px solid var(--line);padding-top:8px}
    .wt-console input[type=search]{font:inherit;color:var(--ink);flex:1;min-width:0;border:1px solid var(--line);padding:7px 12px;border-radius:9px;background:#faf9f7}
    .wt-versions{margin-top:10px;border-top:1px solid var(--line)}
    .wt-notes{margin-top:12px;border-top:1px solid var(--line);padding-top:12px}
    .wt-notes h3{margin-bottom:6px}
    .wt-notes-body{white-space:pre-line;font-size:12px;line-height:1.75;color:#6f675c;max-height:210px;overflow:auto;padding-right:4px}
    .wt-notes-body::-webkit-scrollbar{width:7px}.wt-notes-body::-webkit-scrollbar-thumb{background:#ded4c2;border-radius:8px}
    .wt-version{display:flex;align-items:center;gap:12px;padding:11px 0;border-bottom:1px solid #f2efe9}
    .wt-version:last-child{border:0}
    .wt-version>div{flex:1;min-width:0;display:flex;flex-direction:column;gap:1px}
    .wt-version strong{font-size:13px;font-weight:650}
    .wt-version-value{font-size:13px;font-weight:650;font-variant-numeric:tabular-nums;color:#745022;white-space:nowrap}
    .wt-version button{font-size:11px;padding:4px 12px;min-height:28px;white-space:nowrap}
    .wt-gate article p{font-size:13px}
    .wt-mod-pack{border:1px solid #efe9df;border-radius:13px;padding:12px 14px;margin-top:12px;background:#fdfcfa}
    .wt-mod-pack strong{font-size:13px;font-weight:650}
    .wt-console .wt-mod-remove{font-size:11px;padding:4px 10px;min-height:28px}
    .wt-mod-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(78px,1fr));gap:10px;margin-top:12px}
    .wt-mod-item{text-align:center;min-width:0}
    .wt-mod-thumb{width:100%;aspect-ratio:1;object-fit:contain;background:#f4f1ea;border:1px solid #ece6da;border-radius:10px;display:block}
    .wt-mod-item span{display:block;font-size:11px;margin-top:5px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
    .wt-mod-type{font-style:normal;font-size:10px;color:var(--muted)}
    .wt-gate{position:fixed;inset:0;z-index:2147483500;background:#f7f4ee;display:grid;place-items:center;padding:16px;overflow:auto}.wt-gate article{max-width:480px;width:100%;padding:24px;background:white;border:1px solid var(--line);border-radius:18px;box-shadow:0 10px 30px #0001}.wt-gate h2{font-size:22px}.wt-gate p{margin:12px 0;font-size:13px}.wt-gate .wt-controls{display:flex;flex-wrap:wrap;gap:8px}
    .wt-pills{display:flex;flex-wrap:wrap;gap:6px;margin-top:12px}
    .wt-pill{font-size:11px;padding:2px 10px;border-radius:999px;background:#fffdf8;border:1px solid #e6dcc8;color:#745022}
    .wt-inline-pair{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;padding:12px 0;border-bottom:1px solid #f2efe9}
    .wt-inline-pair:last-child{border:0}
    .wt-inline-field{display:flex;flex-direction:column;gap:4px;min-width:0}
    .wt-inline-field strong{font-size:13px;font-weight:650}
    .wt-inline-field input[type=number]{width:100%}
    .wt-setting-block{padding:12px 0;border-bottom:1px solid #f2efe9}
    .wt-setting-block:last-child{border:0}
    .wt-setting-block>h3{margin-bottom:2px}
    .wt-disabled-row{opacity:.48;pointer-events:none}
    .wt-banner{padding:9px 12px;border-radius:10px;background:#fff4df;border:1px solid #ead2a4;color:#745022;font-size:12px;margin:8px 0}
    .wt-dropzone{border:2px dashed #d6cab4;border-radius:13px;padding:14px;text-align:center;color:var(--muted);background:#faf8f3;cursor:pointer;margin-top:10px;font-size:12px;transition:border-color .15s,background .15s}
    .wt-dropzone.drag-over{border-color:#b78643;background:#fff5df;color:#654921}
    .wt-mod-item{cursor:pointer}
    .wt-mod-pack.is-disabled{opacity:.65}
    .wt-lightbox{position:fixed;inset:0;z-index:2147483600;background:rgba(20,18,15,.72);display:grid;place-items:center;padding:18px}
    .wt-lightbox-box{max-width:560px;width:100%;max-height:85vh;overflow:auto;background:#fff;border-radius:16px;padding:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
    .wt-lightbox-frames{display:grid;grid-template-columns:repeat(auto-fill,minmax(120px,1fr));gap:10px;margin-top:12px}
    .wt-lightbox-frame{border:1px solid var(--line);border-radius:10px;padding:8px;text-align:center;background:#faf8f4}
    .wt-lightbox-frame img{width:100%;height:110px;object-fit:contain;display:block}
    .wt-room-note{font-size:11px;padding:2px 8px;border-radius:999px;background:#fff5df;color:#745022;border:1px solid #ead2a4;max-width:160px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
    .wt-note-editor{display:flex;gap:6px;width:100%;margin-top:6px;align-items:center}
    .wt-console input[type=text],.wt-console select{font:inherit;color:var(--ink);border:1px solid var(--line);padding:6px 10px;border-radius:8px;background:#faf9f7;min-width:0}
    .wt-packager-details{margin-top:14px;border-top:1px solid var(--line);padding-top:12px}
    .wt-packager-details summary{cursor:pointer;font-weight:650;font-size:13px}
    .wt-packager{display:grid;gap:10px;margin-top:10px}
    .wt-valid-list{font-size:12px;display:grid;gap:4px}
    .wt-valid-ok{color:#4b6b36}
    .wt-valid-err{color:#b03a2e}
    .wt-report-metrics{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px;margin:10px 0}
    .wt-report-cell{padding:10px 12px;border-radius:11px;background:#faf8f3;border:1px solid #eee7d8}
    .wt-report-cell strong{display:block;font-size:20px;font-variant-numeric:tabular-nums}
    .wt-report-cell span{font-size:11px;color:var(--muted)}
    @media(max-width:680px){.wt-stats,.wt-report-metrics{grid-template-columns:repeat(2,1fr)}.wt-content{padding:14px}.wt-console header{padding:16px 16px 10px}.wt-console nav{padding:0 14px 10px}.wt-console footer{padding:10px 14px}.wt-progress-grid{gap:14px}.wt-speeds{gap:6px}.wt-console .wt-speed{padding:8px}.wt-inline-pair{grid-template-columns:1fr}}
    `;
    doc.head.append(style);
  }
  function el(tag,text,parent,cls){const n=doc.createElement(tag);if(text!==undefined)n.textContent=text;if(cls)n.className=cls;parent?.append(n);return n;}
  function button(text,parent,action,cls){const n=el('button',text,parent,cls);n.type='button';n.onclick=action;return n;}
  function syncHitRegion(){
    if(typeof window.__WUWA_SYNC_HIT_REGION__!=='function')return false;
    const run=()=>{try{window.__WUWA_SYNC_HIT_REGION__({updateNativeInput:false});}catch{}};
    if(typeof window.requestAnimationFrame==='function')window.requestAnimationFrame(run);else run();
    return true;
  }
  const B64_ALPHA='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  function bytesToBase64(bytes){
    const arr=bytes instanceof Uint8Array?bytes:new Uint8Array(bytes||0);
    let out='';
    for(let i=0;i<arr.length;i+=3){
      const b0=arr[i],has1=i+1<arr.length,has2=i+2<arr.length;
      const b1=has1?arr[i+1]:0,b2=has2?arr[i+2]:0;
      out+=B64_ALPHA[b0>>2]+B64_ALPHA[((b0&3)<<4)|(b1>>4)]+(has1?B64_ALPHA[((b1&15)<<2)|(b2>>6)]:'=')+(has2?B64_ALPHA[b2&63]:'=');
    }
    return out;
  }
  let crcTable=null;
  function crc32(bytes){
    if(!crcTable){
      crcTable=new Uint32Array(256);
      for(let i=0;i<256;i++){let c=i;for(let k=0;k<8;k++)c=(c&1)?(0xedb88320^(c>>>1)):(c>>>1);crcTable[i]=c>>>0;}
    }
    let crc=0xffffffff;
    for(let i=0;i<bytes.length;i++)crc=crcTable[(crc^bytes[i])&0xff]^(crc>>>8);
    return (crc^0xffffffff)>>>0;
  }
  function utf8Bytes(str){
    if(typeof TextEncoder==='function')return new TextEncoder().encode(String(str||''));
    const encoded=unescape(encodeURIComponent(String(str||''))),out=new Uint8Array(encoded.length);
    for(let i=0;i<encoded.length;i++)out[i]=encoded.charCodeAt(i);
    return out;
  }
  function buildStoreZip(entries){
    const locals=[],centrals=[];let offset=0;
    const pushU16=(view,pos,v)=>view.setUint16(pos,v,true);
    const pushU32=(view,pos,v)=>view.setUint32(pos,v>>>0,true);
    for(const entry of entries){
      const nameBytes=utf8Bytes(entry.name),data=entry.data instanceof Uint8Array?entry.data:new Uint8Array(entry.data||0);
      const crc=crc32(data);
      const lh=new Uint8Array(30+nameBytes.length),lv=new DataView(lh.buffer);
      pushU32(lv,0,0x04034b50);pushU16(lv,4,20);pushU16(lv,6,0x0800);pushU16(lv,8,0);pushU16(lv,10,0);pushU16(lv,12,0);
      pushU32(lv,14,crc);pushU32(lv,18,data.length);pushU32(lv,22,data.length);pushU16(lv,26,nameBytes.length);pushU16(lv,28,0);
      lh.set(nameBytes,30);
      const ch=new Uint8Array(46+nameBytes.length),cv=new DataView(ch.buffer);
      pushU32(cv,0,0x02014b50);pushU16(cv,4,20);pushU16(cv,6,20);pushU16(cv,8,0x0800);pushU16(cv,10,0);pushU16(cv,12,0);pushU16(cv,14,0);
      pushU32(cv,16,crc);pushU32(cv,20,data.length);pushU32(cv,24,data.length);pushU16(cv,28,nameBytes.length);pushU16(cv,30,0);pushU16(cv,32,0);pushU16(cv,34,0);pushU16(cv,36,0);
      pushU32(cv,38,0);pushU32(cv,42,offset);
      ch.set(nameBytes,46);
      locals.push(lh,data);centrals.push(ch);offset+=lh.length+data.length;
    }
    const cdStart=offset;let cdSize=0;for(const c of centrals)cdSize+=c.length;
    const eocd=new Uint8Array(22),ev=new DataView(eocd.buffer);
    pushU32(ev,0,0x06054b50);pushU16(ev,4,0);pushU16(ev,6,0);pushU16(ev,8,entries.length);pushU16(ev,10,entries.length);
    pushU32(ev,12,cdSize);pushU32(ev,16,cdStart);pushU16(ev,20,0);
    const out=new Uint8Array(offset+cdSize+22);let pos=0;
    for(const part of locals){out.set(part,pos);pos+=part.length;}
    for(const part of centrals){out.set(part,pos);pos+=part.length;}
    out.set(eocd,pos);
    return out;
  }
  function validateModImageBytes(u8,filename){
    const name=String(filename||'');
    const ext=(name.split('.').pop()||'').toLowerCase();
    if(!u8||!u8.length)return {ok:false,format:'',message:'图片文件为空：'+name};
    if(u8.length>8*1024*1024)return {ok:false,format:'',message:'单张图片超过 8MB 限制：'+name};
    const isPng=u8.length>=8&&u8[0]===0x89&&u8[1]===0x50&&u8[2]===0x4e&&u8[3]===0x47&&u8[4]===0x0d&&u8[5]===0x0a&&u8[6]===0x1a&&u8[7]===0x0a;
    const isJpg=u8.length>=3&&u8[0]===0xff&&u8[1]===0xd8&&u8[2]===0xff;
    const isWebp=u8.length>=12&&u8[0]===0x52&&u8[1]===0x49&&u8[2]===0x46&&u8[3]===0x46&&u8[8]===0x57&&u8[9]===0x45&&u8[10]===0x42&&u8[11]===0x50;
    const isGif=u8.length>=6&&u8[0]===0x47&&u8[1]===0x49&&u8[2]===0x46&&u8[3]===0x38&&(u8[4]===0x37||u8[4]===0x39)&&u8[5]===0x61;
    const matched=(ext==='png'&&isPng)||((ext==='jpg'||ext==='jpeg')&&isJpg)||(ext==='webp'&&isWebp)||(ext==='gif'&&isGif);
    if(!matched)return {ok:false,format:'',message:'文件头魔数与后缀不匹配：'+name};
    const warn=u8.length>4*1024*1024?'（体积偏大，建议压缩到 4MB 内）':'';
    return {ok:true,format:ext.toUpperCase(),message:'校验通过 · '+ext.toUpperCase()+' · '+Math.max(1,Math.round(u8.length/1024))+'KB'+warn};
  }
  return {el,button,syncHitRegion,bytesToBase64,utf8Bytes,buildStoreZip,validateModImageBytes};
}

function createAssistantUpdateGate({window,result,retry,install,quit}){
  const {el,button,syncHitRegion}=assistantUi(window),root=el('section',undefined,window.document.body,'wt-gate');
  root.setAttribute('role','alertdialog');root.setAttribute('aria-modal','true');root.setAttribute('data-wuwa-interactive','1');root.tabIndex=-1;
  if(syncHitRegion()){try{window.__TAURI_INTERNALS__?.invoke?.('set_main_swallow_mouse',{enabled:true})?.catch?.(()=>{});}catch{}}
  const card=el('article',undefined,root),title=el('h2','需要更新',card),message=el('p','',card);
  el('p','新版本来自本项目 GitHub 发布。更新会保留账号、图鉴缓存与设置，支持自动下载、校验、备份并重启升级。',card,'wt-muted');
  const actions=el('div',undefined,card,'wt-controls'),status=el('p','',card,'wt-notice');
  let busy=false;
  const update=button('一键更新',actions,async()=>{
    if(busy)return;busy=true;update.disabled=true;status.textContent='正在下载并校验，请稍候…';
    try{const r=await install();status.textContent=r.message;}catch(e){status.textContent=e.message;busy=false;update.disabled=false;}
  },'wt-primary');
  button('重试检测',actions,async()=>{try{const r=await retry();status.textContent=r.message;}catch(e){status.textContent=e.message;}});
  button('退出桌宠',actions,()=>quit().catch(e=>{status.textContent=e.message;}));
  const apply=r=>{title.textContent='请更新至 '+r.version;message.textContent=r.message;};apply(result);root.focus();
  return {update:apply};
}

function createAssistantDashboard(d){
  const {window}=d,{el,button,syncHitRegion,bytesToBase64,utf8Bytes,buildStoreZip,validateModImageBytes}=assistantUi(window),doc=window.document;
  let closed=false,timer=null,officialTimer=null,installTimer=null,refreshing=false,tab='overview',value=null,renderView=()=>{},pending=0,saveQueue=Promise.resolve();
  let activeLightboxCleanup=null;
  function withTimeout(promise,label,ms=10000){let timeout;return Promise.race([promise,new Promise((_,reject)=>{timeout=window.setTimeout(()=>reject(new Error(label+'超时，请检查网络后重试')),ms);})]).finally(()=>window.clearTimeout(timeout));}
  async function copyToClipboard(text){
    const str=String(text||'');
    try{if(window.navigator?.clipboard?.writeText){await window.navigator.clipboard.writeText(str);return true;}}catch{}
    try{
      const ta=doc.createElement('textarea');ta.value=str;ta.style.cssText='position:fixed;left:-9999px;top:-9999px';
      doc.body.append(ta);ta.select?.();const ok=doc.execCommand?.('copy');ta.remove();return ok!==false;
    }catch{return false;}
  }
  function triggerDownload(filename,blobOrUrl){
    const link=doc.createElement('a');
    let objectUrl='';
    if(typeof blobOrUrl==='string'){link.href=blobOrUrl;}
    else if(typeof window.URL?.createObjectURL==='function'){objectUrl=window.URL.createObjectURL(blobOrUrl);link.href=objectUrl;}
    else return false;
    link.download=filename;doc.body.append(link);link.click?.();link.remove();
    if(objectUrl&&typeof window.URL?.revokeObjectURL==='function')window.setTimeout(()=>window.URL.revokeObjectURL(objectUrl),1000);
    return true;
  }
  const root=el('section',undefined,d.mount||doc.body,'wt-console');root.tabIndex=-1;root.setAttribute('role','dialog');root.setAttribute('aria-label','桌宠控制台');
  // 挂进官方面板的「控制台」页时改成流式布局：外框、圆角和阴影都由面板提供。
  if(d.mount)root.setAttribute('data-embedded','true');
  else{root.setAttribute('data-wuwa-interactive','1');syncHitRegion();}
  // 面板外观（透明度/背景图）提升到整个控制台作用域：进任何页签前就先独立应用一次，
  // 进入「外观与 Mod」时再把滑杆与按钮接上，之后由这些控件实时同步。
  let captureButtons=null,opacityInput=null,clearBgBtn=null;
  function applyDashboardStyle(){
    const c=d.atlas.capture?.value||{};
    d.atlas.applyCaptureStyle?.();
    const mode=c.mode==='green'?'green':'off';
    if(captureButtons){captureButtons.off.className=mode==='off'?'wt-primary':'';captureButtons.green.className=mode==='green'?'wt-primary':'';}
    const panelOpacity=Math.max(.35,Math.min(1,Number(c.panelOpacity)||.96));
    if(opacityInput)opacityInput.value=panelOpacity;
    if(clearBgBtn)clearBgBtn.disabled=!c.panelBackground;
    if(d.mount){root.style.opacity='';root.style.backgroundImage='';}
    else{root.style.opacity=String(panelOpacity);root.style.backgroundImage=c.panelBackground?`url("${String(c.panelBackground).replace(/"/g,'%22')}")`:'';}
  }
  applyDashboardStyle();
  const header=el('header',undefined,root);
  const eyebrow=el('div',undefined,header,'wt-row wt-between');el('div','__WUWA_BRAND__',eyebrow,'wt-eyebrow');
  button('×',eyebrow,close,'wt-close').setAttribute('aria-label','关闭控制台，后台继续运行');
  const heading=el('div',undefined,header,'wt-row wt-between');el('h2','桌宠控制台',heading);const badge=el('span','读取中',heading,'wt-badge paused');
  const nav=el('nav',undefined,root),content=el('main',undefined,root,'wt-content'),footer=el('footer',undefined,root);
  el('span','关闭面板后，后台任务继续运行',footer);const version=button('v'+d.version+' · 检查更新',footer,()=>showTab('system'));
  // 底栏版本号统一取本仓库发布号：Windows 侧的 d.version 是上游 MOD 版本（1.2），
  // 和设置页「全图鉴版本」不是同一个号，直接显示会和 Mac 对不上。
  withTimeout(d.atlas.request('/community/version',{}),'本机版本读取').then(r=>{if(r&&r.current)version.textContent='v'+r.current+' · 检查更新';else version.textContent='版本未知 · 检查更新';}).catch(()=>{version.textContent='版本未知 · 检查更新';});
  const notice=el('div','',header,'wt-notice');
  const tabs=[
    ['overview','概览'],
    ['automation','自动助手'],
    ['records','统计与记录'],
    ['rooms','联机房间'],
    ['mods','外观与 Mod'],
    ['system','系统与更新'],
  ];
  const tabAliases={settings:'automation',rewards:'records',daily:'records',update:'system'};
  const resolveTab=key=>{const mapped=tabAliases[key]||key;return tabs.some(([name])=>name===mapped)?mapped:null;};
  const navButtons={};
  for(const [key,label]of tabs)navButtons[key]=button(label,nav,()=>showTab(key));
  const fmt=n=>Number(n||0).toLocaleString('zh-CN');
  function close(){if(closed)return;closed=true;activeLightboxCleanup?.();activeLightboxCleanup=null;window.clearInterval(timer);window.clearInterval(officialTimer);window.clearInterval(installTimer);root.remove();if(!d.mount)syncHitRegion();d.onClose?.();}
  function checkOfficialNotice(){withTimeout(d.atlas.request('/official/update-check',{}),'官方版本检查').then(r=>{if(r.updateAvailable)notice.textContent='检测到官方 '+r.latestVersion+'，请打开「系统与更新」查看，或到官方桌宠页下载原版。';}).catch(()=>{});}
  async function change(changes){
    pending++;
    saveQueue=saveQueue.catch(()=>{}).then(async()=>{try{value=await d.configure(changes);notice.textContent='设置已保存';}catch(e){notice.textContent='保存失败：'+e.message;}finally{pending--;if(!closed)paint();}});
    await saveQueue;
  }
  function card(parent=content,cls=''){return el('section',undefined,parent,'wt-card '+cls);}
  function setBadge(){const r=value?.runtime||{},on=value?.settings?.enabled;
    const chest=!!value?.settings?.auto_chest;
    if(value?.update_required){badge.textContent='等待更新';badge.className='wt-badge paused';return;}
    if(on&&r.balance_paused){badge.textContent='点数达上限 · 待机';badge.className='wt-badge paused';return;}
    badge.textContent=on?(r.quiet===false?(chest?'点击避让 · 开箱值守':'输入中 · 点击暂停'):'运行中'):(chest?(r.logged_in?'开箱值守':'开箱待登录'):'已暂停');
    badge.className='wt-badge'+((!on&&!chest)?' paused':'');}
  function logRows(parent,items){parent.replaceChildren();if(!items.length){el('div','暂无真实开箱记录。原版账号成功领奖后会自动记录。',parent,'wt-empty');return;}
    for(const item of items){
      const row=el('div',undefined,parent,'wt-log');el('span','♧',row,'wt-log-icon');const text=el('div',undefined,row,'wt-log-main');
      el('strong',item.name||item.asset_name,text);el('div',new Date(item.time*1000).toLocaleString('zh-CN',{hour12:false})+' · '+(item.side==='left'?'宝箱1':'宝箱2')+' · '+(item.source==='automatic'?'自动领取':'手动领取')+' · 消耗 '+fmt(item.cost),text,'wt-muted');
      el('span',item.rarity||'奖励',row,'wt-rarity');
    }
  }
  function showTab(rawKey){
    const key=resolveTab(rawKey)||'overview';
    captureButtons=null;opacityInput=null;clearBgBtn=null;
    tab=key;d.onTabChange?.(key);content.replaceChildren();notice.textContent='';for(const[k,n]of Object.entries(navButtons))n.className=k===key?'active':'';
    if(key==='overview'){
      const hero=card(content,'warm');el('h3','运行状态与快捷控制',hero);el('p','自动功能与官方账号共用同一个余额与冷却；关闭面板后后台继续运行',hero,'wt-muted');
      const controls=el('div',undefined,hero,'wt-controls');button('启动后台',controls,()=>change({enabled:true}),'wt-primary');button('暂停点击',controls,()=>change({enabled:false}));button('停止全部自动任务',controls,()=>change({enabled:false,auto_chest:false,auto_emote:false}));
      const pills=el('div',undefined,hero,'wt-pills'),speedPill=el('span','',pills,'wt-pill'),chestPill=el('span','',pills,'wt-pill'),emotePill=el('span','',pills,'wt-pill');
      const stats=el('div',undefined,content,'wt-stats'),numbers=[];
      for(const label of ['可用点数','累计点数','本次发送','本次开箱']){const c=card(stats,'wt-stat');el('div',label,c,'wt-label');numbers.push(el('div','—',c,'wt-number'));el('div',label==='可用点数'?'原版账号余额':label==='累计点数'?'原版累计数据':label==='本次发送'?'关闭窗口不会清零':'真实成功领取',c,'wt-label');}
      const chests=card(),chestHead=el('div',undefined,chests,'wt-row wt-between');el('h3','宝箱进度',chestHead);button('调整自动策略',chestHead,()=>showTab('automation'));const grid=el('div',undefined,chests,'wt-progress-grid'),progress={};
      for(const side of ['left','right']){const c=el('div',undefined,grid),r=el('div',undefined,c,'wt-row wt-between');el('span',side==='left'?'宝箱1':'宝箱2',r);const text=el('span','—',r,'wt-muted'),track=el('div',undefined,c,'wt-track'),fill=el('span','',track);progress[side]={text,fill};}
      const hint=el('p','',chests,'wt-muted');hint.style.marginTop='10px';
      const recent=card(),recentHead=el('div',undefined,recent,'wt-row wt-between');el('h3','最近获得',recentHead);button('查看全部',recentHead,()=>showTab('records'));const logs=el('div',undefined,recent);
      renderView=()=>{const r=value.runtime||{},s=value.settings;
        const officialProb=Number(d.officialRandomEmoteProbability?.()||0);
        speedPill.textContent='点击速度：'+(s.speed||5)+' 次/秒';
        chestPill.textContent='自动开箱：'+(s.auto_chest?'开启':'关闭');
        emotePill.textContent=officialProb>0?'打字表情：官方开启':'打字表情：'+(s.auto_emote?'开启':'关闭');
        [r.balance,r.total,value.session,value.session_chests].forEach((n,i)=>numbers[i].textContent=n===undefined?'—':fmt(n));
        for(const side of ['left','right']){const c=r.chests?.[side],ms=c?.remaining||0;progress[side].text.textContent=!r.logged_in?'需要登录':c?.ready?'可开启':Math.floor(ms/60000)+':'+String(Math.ceil(ms/1000)%60).padStart(2,'0');progress[side].fill.style.width=(c?.ready?100:Math.max(0,100*(1-ms/(r.chests?.cooldown||1800000))))+'%';}
        hint.textContent=(s.auto_chest?'自动开箱已开启':'自动开箱已关闭')+' · 余额至少 '+fmt(Math.max(s.threshold,1000))+'，按钮出现约 2 秒后领取';
        logRows(logs,(value.rewards||[]).slice(0,3));};
    }else if(key==='automation'){
      const searchCard=card();searchCard.setAttribute('data-search-card','true');
      const searchRow=el('div',undefined,searchCard,'wt-row'),searchInput=el('input',undefined,searchRow);
      searchInput.type='search';searchInput.setAttribute('data-settings-search','true');searchInput.setAttribute('aria-label','搜索自动化与设置');searchInput.setAttribute('placeholder','搜索点击速度、自动开箱、表情或批量合成…');
      const clearSearch=button('清空',searchRow,()=>{searchInput.value='';applySearch();searchInput.focus();});
      const searchEmpty=el('div','未找到匹配的自动化设置',searchCard,'wt-empty');searchEmpty.hidden=true;
      const settingCards=[],searchCards=[],settingRows=[],cardRows=new Map();
      function trackRow(c,row){settingRows.push(row);cardRows.set(c,[...(cardRows.get(c)||[]),row]);return row;}
      const clickCard=card();settingCards.push(clickCard);el('h3','自动点击与余额策略',clickCard);const fields={};
      function addToggle(parent,key,title,detail){
        const label=el('label',undefined,parent,'wt-setting'),t=el('div',undefined,label);el('h3',title,t);el('p',detail,t,'wt-muted');
        const input=el('input',undefined,label);input.type='checkbox';input.setAttribute('aria-label',title);input.onchange=()=>change({[key]:input.checked});fields[key]=input;trackRow(parent,label);return input;
      }
      function applySearch(){
        const raw=String(searchInput.value||'').trim();
        clearSearch.disabled=!raw;
        if(!raw){
          for(const item of settingRows)item.hidden=false;
          for(const c of settingCards)c.hidden=false;
          for(const item of searchCards)item.hidden=false;
          searchEmpty.hidden=true;return;
        }
        const q=raw.toLowerCase();let hits=0;
        for(const c of settingCards){
          let cardHits=0;
          for(const item of (cardRows.get(c)||[])){const hit=String(item.textContent||'').toLowerCase().includes(q);item.hidden=!hit;if(hit){hits++;cardHits++;}}
          c.hidden=cardHits===0;
        }
        for(const item of searchCards){const hit=String(item.textContent||'').toLowerCase().includes(q);item.hidden=!hit;if(hit)hits++;}
        searchEmpty.hidden=hits>0;
      }
      searchInput.oninput=applySearch;
      addToggle(clickCard,'enabled','后台自动点击','使用桌宠原版计数；打字、Shift 和鼠标拖拽时暂停');
      const speedBlock=el('div',undefined,clickCard,'wt-setting-block');trackRow(clickCard,speedBlock);el('h3','点击速度',speedBlock);el('p','按真实打字与点击频率选择合适的档位',speedBlock,'wt-muted');
      const speedButtons={},speedGrid=el('div',undefined,speedBlock,'wt-speeds');
      for(const[n,label]of [[1,'轻缓 · 1 次/秒'],[5,'标准 · 5 次/秒'],[10,'快速 · 10 次/秒']]){const b=button('',speedGrid,()=>change({speed:n}),'wt-speed');el('strong',label,b);el('span','键盘或鼠标操作时自动暂停',b);speedButtons[n]=b;}
      addToggle(clickCard,'auto_click_balance','按可用点数自动启停','开启后台自动点击后生效；高于上限暂停触发点击，低于下限自动恢复（不关闭后台点击总开关）');
      const pair=el('div',undefined,clickCard,'wt-setting-block wt-inline-pair');trackRow(clickCard,pair);
      for(const[key,title,detail]of [['auto_click_below','低于此可用点数时开启','低于下限后自动恢复点击'],['auto_click_above','高于此可用点数时关闭','高于上限后自动暂停点击']]){
        const field=el('label',undefined,pair,'wt-inline-field');el('strong',title,field);el('p',detail,field,'wt-muted');
        const input=el('input',undefined,field);input.type='number';input.min=0;input.max=1000000000;input.step=1;input.setAttribute('aria-label',title);input.onchange=()=>change({[key]:Number(input.value)});fields[key]=input;
      }
      const chestCard=card();settingCards.push(chestCard);el('h3','自动开箱',chestCard);
      addToggle(chestCard,'auto_chest','自动开宝箱','不等待键鼠空闲；沿用原版登录、冷却、余额与服务器奖励');
      const limitRow=el('label',undefined,chestCard,'wt-setting'),limitText=el('div',undefined,limitRow);trackRow(chestCard,limitRow);el('h3','自动开箱余额阈值',limitText);el('p','仍需达到原版宝箱实际费用（当前至少 1,000）',limitText,'wt-muted');const limit=el('input',undefined,limitRow);limit.type='number';limit.min=1;limit.max=1000000000;limit.onchange=()=>change({threshold:Number(limit.value)});fields.threshold=limit;
      const emoteCard=card();settingCards.push(emoteCard);el('h3','表情触发与快捷键',emoteCard);
      const officialEmoteBanner=el('p','',emoteCard,'wt-banner');officialEmoteBanner.setAttribute('data-official-emote-banner','true');officialEmoteBanner.hidden=true;
      const autoEmoteInput=addToggle(emoteCard,'auto_emote','打字自动表情','先在背包装备表情；跟随真实打字与点击次数弹出（支持随机或固定间隔），自动避让后台连点，无需辅助功能权限');
      const autoEmoteRow=autoEmoteInput.parentNode;
      const freqRow=el('div',undefined,emoteCard,'wt-setting'),freqText=el('div',undefined,freqRow);trackRow(emoteCard,freqRow);
      el('h3','自动表情间隔',freqText);const freqSub=el('p','约每 X 次真实按键或点击随机触发一次（±40% 随机波动；后台自动点击不计入）',freqText,'wt-muted');
      const freqControls=el('div',undefined,freqRow,'wt-row');
      const randBtn=button('随机',freqControls,()=>change({auto_emote_random:value?.settings?.auto_emote_random===false}),'wt-slot');
      randBtn.setAttribute('data-emote-random','true');
      const freqInput=el('input',undefined,freqControls);freqInput.type='number';freqInput.min=1;freqInput.max=1000;freqInput.step=1;freqInput.setAttribute('aria-label','自动表情平均间隔');
      freqInput.onchange=()=>change({auto_emote_interval:Math.max(1,Math.min(1000,Math.round(Number(freqInput.value)||25)))});
      fields.auto_emote_interval=freqInput;
      const slotRow=el('div',undefined,emoteCard,'wt-setting'),slotText=el('div',undefined,slotRow);trackRow(emoteCard,slotRow);
      el('h3','自动表情槽位（1～5）',slotText);el('p','对应背包已装备的 1～5 号表情；点单个号码直接只发该表情，再点其他号码可多选随机',slotText,'wt-muted');
      const slotGroup=el('div',undefined,slotRow,'wt-slots');
      const allSlotBtn=button('全部',slotGroup,()=>{
        const cur=(Number(value?.settings?.auto_emote_slots)||31)&31||31;
        if(cur!==31)return change({auto_emote_slots:31});
      },'wt-slot');
      allSlotBtn.setAttribute('data-emote-slot','all');
      const slotButtons=[];
      for(let i=0;i<5;i++){
        const bit=1<<i;
        const btn=button(String(i+1),slotGroup,()=>{
          const cur=(Number(value?.settings?.auto_emote_slots)||31)&31||31;
          const next=cur===31?bit:(cur&bit?((cur&~bit)||31):(cur|bit));
          return change({auto_emote_slots:next});
        },'wt-slot');
        btn.setAttribute('data-emote-slot',String(i+1));
        slotButtons.push(btn);
      }
      addToggle(emoteCard,'emote_hotkeys','Alt+1～5 快捷表情','全局按 Alt+1～5 直接发送对应槽位表情');
      const emoteHint=el('p','',emoteCard,'wt-muted');emoteHint.setAttribute('data-emote-hint','true');
      const synthCard=card();searchCards.push(synthCard);el('h3','背包批量合成',synthCard);el('p','只消耗官方背包中数量大于 1 的多余副本（保留本体），不会提交本地或 Mod 外观。',synthCard,'wt-muted');
      const toolRow=el('div',undefined,synthCard,'wt-controls'),synthStatus=el('p','',synthCard,'wt-notice'),synthButtons=[];
      async function runSynthesis(kind,label){
        for(const b of synthButtons)b.disabled=true;
        synthStatus.textContent='正在按官方背包重复数量执行'+label+'…';
        try{
          const r=await d.atlas.synthesizeDuplicates?.(kind);
          if(!r){synthStatus.textContent='当前客户端暂不支持批量合成';return;}
          const batches=Number(r.batches)||0,groups=Array.isArray(r.groups)?r.groups.length:Number(r.groups)||0;
          synthStatus.textContent=r.count?('已消耗 '+r.count+' 个多余副本'+(batches?' · 提交 '+batches+' 批':'')+(groups?' · '+groups+' 组':'')+'，正在刷新官方背包'):'没有可合成的多余副本，请先刷新官方背包';
        }catch(e){synthStatus.textContent='合成失败：'+e.message;}
        finally{for(const b of synthButtons)b.disabled=false;}
      }
      synthButtons.push(button('批量同阶合成（5 合 1）',toolRow,()=>runSynthesis('same-level','同阶合成'),'wt-primary'));
      synthButtons.push(button('批量升阶合成（10 合 1）',toolRow,()=>runSynthesis('upgrade','升阶合成')));
      const synthLogBtn=button('查看合成日志',toolRow,()=>toggleSynthLog());synthLogBtn.setAttribute('data-synth-log-btn','true');
      const synthLog=el('div',undefined,synthCard,'wt-synth-log');synthLog.hidden=true;
      let synthLogOpen=false;
      function synthLogTime(value){
        if(value===undefined||value===null||value==='')return '时间未知';
        const n=Number(value),date=Number.isFinite(n)?new Date(n<1e12?n*1000:n):new Date(value);
        return isNaN(date.getTime())?'时间未知':date.toLocaleString('zh-CN',{hour12:false});
      }
      async function toggleSynthLog(){
        if(synthLogOpen){synthLogOpen=false;synthLog.hidden=true;return;}
        synthLogOpen=true;synthLog.hidden=false;synthLog.replaceChildren();
        el('div','正在读取合成日志…',synthLog,'wt-muted');
        try{
          const r=await d.atlas.request('/diagnostic/synth/list',{limit:20});
          const rows=Array.isArray(r?.entries)?r.entries:Array.isArray(r?.items)?r.items:Array.isArray(r?.logs)?r.logs:[];
          synthLog.replaceChildren();
          if(!rows.length){el('div','暂无合成日志',synthLog,'wt-empty');return;}
          for(const item of rows){
            const raw=item&&typeof item==='object'?item:{},entry=raw.entry&&typeof raw.entry==='object'?raw.entry:raw;
            const kindText=String(entry.kind||'').toLowerCase().includes('up')||entry.kind==='升阶'?'升阶':'同阶';
            const ok=!entry.error;
            const logRow=el('div',undefined,synthLog,'wt-log'),main=el('div',undefined,logRow,'wt-log-main');
            el('strong',kindText+'合成 · '+(ok?'成功':'失败'),main);
            let line=synthLogTime(raw.time??entry.time??entry.startedAt)+' · 消耗 '+(Number(entry.consumed)||0)+' 个';
            if(entry.batches!==undefined)line+=' · '+entry.batches+' 批';
            if(entry.durationMs!==undefined)line+=' · '+Math.round(Number(entry.durationMs)||0)+' ms';
            el('div',line,main,'wt-muted');
            if(entry.error)el('div',String(entry.error),main,'wt-muted');
            el('span',ok?'成功':'失败',logRow,'wt-rarity');
          }
        }catch(e){
          synthLog.replaceChildren();
          el('div','合成日志读取失败：'+e.message,synthLog,'wt-empty');
        }
      }
      renderView=()=>{
        applySearch();
        const officialProb=Number(d.officialRandomEmoteProbability?.()||0);
        const officialOn=officialProb>0;
        for(const[k,input]of Object.entries(fields)){
          if(doc.activeElement===input)continue;
          if(input.type==='checkbox'){input.checked=k==='auto_emote'&&officialOn?false:!!value.settings[k];}
          else input.value=value.settings[k]??(k==='auto_emote_interval'?25:'');
        }
        officialEmoteBanner.hidden=!officialOn;
        if(officialOn)officialEmoteBanner.textContent='检测到官方随机表情已开启（概率 '+officialProb+'%），已自动关闭社区打字自动表情并停用下方触发设置；Alt+1～5 快捷键仍可用。';
        autoEmoteInput.disabled=officialOn;
        randBtn.disabled=officialOn;
        freqInput.disabled=officialOn;
        allSlotBtn.disabled=officialOn;
        for(const btn of slotButtons)btn.disabled=officialOn;
        if(autoEmoteRow?.classList)autoEmoteRow.classList.toggle('wt-disabled-row',officialOn);
        if(freqRow?.classList)freqRow.classList.toggle('wt-disabled-row',officialOn);
        if(slotRow?.classList)slotRow.classList.toggle('wt-disabled-row',officialOn);
        for(const[n,b]of Object.entries(speedButtons))b.className='wt-speed'+(Number(n)===value.settings.speed?' active':'');
        const stats=value?.runtime?.emote||d.atlas?.assistant?.emoteStats||{};
        const isRandom=value?.settings?.auto_emote_random!==false;
        randBtn.className='wt-slot'+(isRandom?' active':'');
        randBtn.setAttribute('aria-pressed',String(isRandom));
        freqSub.textContent=isRandom?'约每 X 次真实按键或点击随机触发一次（±40% 随机波动；后台自动点击不计入）':'每 X 次真实按键或点击固定触发一次（随机波动已关闭；后台自动点击不计入）';
        const mask=(Number(value?.settings?.auto_emote_slots)||31)&31||31;
        const hasSlots=Array.isArray(stats.slots)&&stats.slots.length>0;
        allSlotBtn.className='wt-slot'+(mask===31?' active':'');
        for(let i=0;i<5;i++)slotButtons[i].className='wt-slot'+((mask&(1<<i))?' active':'');
        const selectedEquipped=hasSlots?stats.slots.some((name,i)=>String(name||'').trim()&&(mask&(1<<i))):true;
        const remainPrefix=isRandom?' · 距下次约 ':' · 距下次 ';
        emoteHint.textContent=officialOn?'已由官方随机表情接管（可在官方设置中调整或关闭）；Alt+1～5 快捷表情不受影响'
          :!value.settings.auto_emote?'打字自动表情已关闭'
          :(hasSlots&&!stats.slots.some(s=>String(s||'').trim()))||(!hasSlots&&stats.reason==='no-selection')?'请先在背包装备至少一个表情'
          :(hasSlots?!selectedEquipped:stats.reason==='slot-empty')?'所选槽位暂未装备表情，请换选已装备的槽位或点「全部」'
          :stats.sent?'本次已触发 '+stats.sent+' 次'+(stats.remaining?remainPrefix+stats.remaining+' 次点击/按键':'')
          :'待命中'+(stats.remaining?remainPrefix+stats.remaining+' 次点击/按键':'：跟随真实打字与点击次数触发');};
    }else if(key==='records'){
      const reportCard=card();reportCard.setAttribute('data-daily-report','true');
      const reportHead=el('div',undefined,reportCard,'wt-row wt-between');el('h3','今日手速与摸鱼日报',reportHead);
      const rankPill=el('span','初来乍到',reportHead,'wt-pill');
      const reportSub=el('p','统计实时 APM、今日手速峰值、开箱数与常用表情',reportCard,'wt-muted');
      const reportMetrics=el('div',undefined,reportCard,'wt-report-metrics');
      const metricEls=[];
      for(const label of ['当前 APM','峰值 APM','今日点击','今日宝箱']){
        const cell=el('div',undefined,reportMetrics,'wt-report-cell');
        metricEls.push(el('strong','0',cell));
        el('span',label,cell);
      }
      const emoteSummary=el('p','常用表情：暂无',reportCard,'wt-muted');
      const reportActions=el('div',undefined,reportCard,'wt-controls');
      function buildReport(){
        const rep=value?.daily_report||{};
        const apm=Math.max(Number(d.liveApm?.()||0),Number(value?.current_apm||rep.apm||0));
        const weekToday=value?.weekly?.normal?.at?.(-1)?.count||0;
        return {
          date:rep.date||new Date().toISOString().slice(0,10),
          apm,
          peakApm:Math.max(apm,Number(rep.peak_apm||0)),
          clicks:Number(rep.clicks??weekToday)||0,
          chests:Number(rep.chests||0),
          activeMinutes:Number(rep.active_minutes||0),
          character:rep.active_character||value?.active_character||'鸣潮桌宠',
          rank:rep.rank||'初来乍到',
          topEmotes:Array.isArray(rep.top_emotes)?rep.top_emotes:[],
        };
      }
      button('复制日报文案',reportActions,async()=>{
        const r=buildReport();
        const topText=r.topEmotes.length?r.topEmotes.slice(0,3).map(e=>e.name+'×'+e.count).join('、'):'暂无';
        const txt=`【鸣潮桌宠日报 ${r.date}】\n角色：${r.character} · 称号：${r.rank}\n今日点击：${fmt(r.clicks)} 次 · 开箱：${r.chests} 个\n当前/峰值手速：${r.apm} / ${r.peakApm} APM · 活跃 ${r.activeMinutes} 分钟\n常用表情：${topText}`;
        const ok=await copyToClipboard(txt);
        notice.textContent=ok?'已复制今日日报文案':'复制失败，请检查剪贴板权限';
      },'wt-primary');
      button('导出日报卡片 PNG',reportActions,()=>{
        const r=buildReport();
        try{
          const canvas=doc.createElement('canvas');
          canvas.width=720;canvas.height=400;
          const ctx=canvas.getContext?.('2d');
          if(!ctx){notice.textContent='当前环境不支持导出图片';return;}
          ctx.fillStyle='#f8f3e8';ctx.fillRect(0,0,720,400);
          ctx.strokeStyle='#dfbf83';ctx.lineWidth=4;ctx.strokeRect(14,14,692,372);
          ctx.fillStyle='#34322e';ctx.font='bold 26px sans-serif';ctx.fillText('鸣潮桌宠 · 今日摸鱼日报',36,64);
          ctx.fillStyle='#8c7961';ctx.font='16px sans-serif';ctx.fillText(`${r.date} · 陪伴角色：${r.character} · 称号：${r.rank}`,36,98);
          const cards=[['今日点击',fmt(r.clicks)],['当前 APM',String(r.apm)],['峰值 APM',String(r.peakApm)],['今日宝箱',String(r.chests)]];
          cards.forEach(([lbl,val],idx)=>{
            const x=36+idx*166,y=132;
            ctx.fillStyle='#ffffff';ctx.fillRect(x,y,150,118);
            ctx.strokeStyle='#e8decb';ctx.lineWidth=2;ctx.strokeRect(x,y,150,118);
            ctx.fillStyle='#745022';ctx.font='bold 28px sans-serif';ctx.fillText(val,x+16,y+58);
            ctx.fillStyle='#8c857a';ctx.font='14px sans-serif';ctx.fillText(lbl,x+16,y+92);
          });
          ctx.fillStyle='#5c5347';ctx.font='16px sans-serif';
          const topStr=r.topEmotes.length?r.topEmotes.slice(0,3).map(e=>`${e.name}(${e.count})`).join(' / '):'暂无';
          ctx.fillText(`活跃分钟：${r.activeMinutes} 分钟   常用表情：${topStr}`,36,304);
          ctx.fillStyle='#a08a6a';ctx.font='13px sans-serif';ctx.fillText('WuwaTappo Full Community',36,356);
          if(typeof canvas.toBlob==='function'){
            canvas.toBlob(blob=>{
              if(!blob){notice.textContent='生成日报图片失败';return;}
              triggerDownload(`wuwa-daily-report-${r.date}.png`,blob);
              notice.textContent='已导出日报卡片 PNG';
            },'image/png');
          }else if(typeof canvas.toDataURL==='function'){
            triggerDownload(`wuwa-daily-report-${r.date}.png`,canvas.toDataURL('image/png'));
            notice.textContent='已导出日报卡片 PNG';
          }
        }catch(e){notice.textContent='导出失败：'+e.message;}
      });
      const weekCard=card();el('h3','最近 7 天统计',weekCard);el('p','根据原版累计点击数的增量统计；本地资源不会切换账本。首次读取仅建立基线。',weekCard,'wt-muted');const summary=el('div','',weekCard),chart=el('div',undefined,weekCard,'wt-chart');
      const reset=button('清零本次发送与开箱次数',weekCard,async()=>{try{await d.reset();await refresh();}catch(e){notice.textContent=e.message;}});
      const legacy=el('p','',weekCard,'wt-muted');legacy.style.marginTop='14px';
      const rewardCard=card();el('h3','真实开箱获得记录',rewardCard);el('p','两种图鉴模式共用记录，仅记录原版服务器成功返回的奖励。最近保留 1,000 条。',rewardCard,'wt-muted');const list=el('div',undefined,rewardCard);
      renderView=()=>{const r=buildReport();metricEls[0].textContent=String(r.apm);metricEls[1].textContent=String(r.peakApm);metricEls[2].textContent=fmt(r.clicks);metricEls[3].textContent=String(r.chests);rankPill.textContent=r.rank;reportSub.textContent=r.date+' · 当前角色：'+r.character+' · 活跃 '+r.activeMinutes+' 分钟';emoteSummary.textContent='常用表情：'+(r.topEmotes.length?r.topEmotes.slice(0,5).map(e=>e.name+' ×'+e.count).join(' · '):'暂无');const week=value.weekly?.normal||[],max=Math.max(1,...week.map(x=>x.count));summary.textContent='今日 '+fmt(week.at(-1)?.count)+' · 昨日 '+fmt(week.at(-2)?.count);chart.replaceChildren();for(const day of week){const col=el('div',undefined,chart,'wt-column');el('div',fmt(day.count),col);const bar=el('div','',col,'wt-bar');bar.style.height=Math.max(3,120*day.count/max)+'px';el('div',day.date.slice(5),col);}legacy.textContent=value.legacy_local?.total?'旧版模拟点数 '+fmt(value.legacy_local.total)+' 已单独存档，不计入真实账号与此统计。':'';logRows(list,value.rewards||[]);};
    }else if(key==='rooms'){
      const c=card();el('h3','去过的房间',c);el('p','成功进入后记录房间号与房主，可添加备注，收藏后置顶。官方联机始终可用；仅本地外观只在本机显示。',c,'wt-muted');const list=el('div',undefined,c);
      const layoutCard=card();el('h3','联机角色样式与布局',layoutCard);
      el('p','只调整本机联机房间内角色的显示大小、透明度与昵称比例，不写入账号。',layoutCard,'wt-muted');
      const memberBox=el('div',undefined,layoutCard),layoutControls={},layoutValues={};
      const roomFormat={scale:v=>Number(v).toFixed(2)+'x',opacity:v=>Math.round(Number(v)*100)+'%',nameScale:v=>Number(v).toFixed(2)+'x'};
      for(const [key,label,min,max,step] of [['scale','联机角色大小',0.3,2,0.05],['opacity','联机角色透明度',0.15,1,0.05],['nameScale','联机昵称大小',0.5,2,0.05]]){
        const row=el('label',undefined,layoutCard,'wt-setting'),text=el('div',undefined,row);el('h3',label,text);
        const head=el('div',undefined,row,'wt-row'),input=el('input',undefined,head);
        input.type='range';input.min=min;input.max=max;input.step=step;input.setAttribute('aria-label',label);input.style.flex='1';input.style.minWidth='120px';
        const valueText=el('b','',head,'wt-version-value');
        input.oninput=()=>{valueText.textContent=roomFormat[key](input.value);try{d.atlas.setRoomLayout?.({[key]:Number(input.value)});}catch(e){notice.textContent=e.message;}};
        layoutControls[key]=input;layoutValues[key]=valueText;
      }
      const layoutActions=el('div',undefined,layoutCard,'wt-controls');
      const arrangeButtons={};
      for(const [mode,label] of [['horizontal','横向排列'],['vertical','纵向排列'],['flank','两侧护法'],['corner','角落叠放']]){
        const btn=button(label,layoutActions,()=>{try{d.atlas.requestRoomArrange?.(mode);paintRoom();}catch(e){notice.textContent=e.message;}});
        btn.setAttribute('data-arrange-mode',mode);
        arrangeButtons[mode]=btn;
      }
      button('重置位置',layoutActions,()=>{try{d.atlas.clearRoomPositions?.();paintRoom();}catch(e){notice.textContent=e.message;}});
      let roomSignature=null,editingRoomCode=null;
      function paintRoom(){
        const members=(Array.isArray(d.atlas.panelState?.value?.roomMembers)?d.atlas.panelState.value.roomMembers:[]).filter(member=>member&&typeof member==='object');
        const signature=members.map(member=>String(member.id)+'|'+String(member.nickname||member.name||'')+'|'+(d.atlas.isRoomMemberHidden?.(member.id)?1:0)).join('~');
        if(signature!==roomSignature){
          roomSignature=signature;memberBox.replaceChildren();
          if(!members.length)el('div','当前未在联机房间或暂未同步成员',memberBox,'wt-empty');
          for(const member of members){
            const row=el('div',undefined,memberBox,'wt-log'),text=el('div',undefined,row,'wt-log-main');
            el('strong',String(member.nickname||member.name||member.id||'未知成员'),text);
            el('div','ID '+String(member.id??'—'),text,'wt-muted');
            const hidden=!!d.atlas.isRoomMemberHidden?.(member.id);
            button(hidden?'显示':'隐藏',row,()=>{try{d.atlas.toggleRoomMemberHidden?.(member.id);roomSignature=null;paintRoom();}catch(e){notice.textContent=e.message;}});
          }
        }
        const layout=d.atlas.roomLayout?.value||{};
        for(const [mode,btn] of Object.entries(arrangeButtons))btn.className=(layout.arrangeMode||'horizontal')===mode?'wt-primary':'';
        for(const [key,input] of Object.entries(layoutControls)){
          const next=Number(layout[key]),val=Number.isFinite(next)?next:1;
          input.value=val;if(layoutValues[key])layoutValues[key].textContent=roomFormat[key](val);
        }
      }
      paintRoom();
      renderView=()=>{
        if(editingRoomCode&&doc.activeElement?.getAttribute?.('data-room-note-input')===editingRoomCode){paintRoom();return;}
        list.replaceChildren();
        if(!value.rooms?.length)el('div','还没有房间历史',list,'wt-empty');
        for(const room of value.rooms||[]){
          const wrap=el('div',undefined,list,'wt-log wt-wrap');
          button(room.favorite?'★':'☆',wrap,async()=>{try{await d.favorite(room.code,!room.favorite);await refresh();}catch(e){notice.textContent=e.message;}});
          const join=button(room.code+' · '+(room.host||'未知房主'),wrap,()=>d.join(room.code).catch(e=>{notice.textContent=e.message;}));join.disabled=value.update_required;
          if(room.note)el('span',room.note,wrap,'wt-room-note');
          button('备注',wrap,()=>{editingRoomCode=editingRoomCode===room.code?null:room.code;renderView();});
          button('删除记录',wrap,async()=>{try{await d.deleteRoom(room.code);await refresh();}catch(e){notice.textContent=e.message;}});
          if(editingRoomCode===room.code){
            const ed=el('div',undefined,wrap,'wt-note-editor');
            const input=el('input',undefined,ed);input.type='text';input.maxLength=60;input.value=room.note||'';input.placeholder='输入房间备注（最多 60 字）';input.style.flex='1';input.setAttribute('data-room-note-input',room.code);
            button('保存',ed,async()=>{try{await d.setRoomNote?.(room.code,input.value);editingRoomCode=null;notice.textContent='房间备注已保存';await refresh();}catch(e){notice.textContent='保存备注失败：'+e.message;}},'wt-primary');
            button('取消',ed,()=>{editingRoomCode=null;renderView();});
          }
        }
        paintRoom();
      };
    }else if(key==='mods'){
      const xform=card();el('h3','挂饰位置 / 大小 / 角度',xform);
      el('p','只修改本机显示，不影响账号联机外观。选择本地挂饰后拖动滑杆即可。',xform,'wt-muted');
      const activeLabel=el('p','',xform,'wt-muted');
      let editId=null;
      const xformControls={},xformValues={};const xformRow=el('div',undefined,xform,'wt-transform-grid');
      const formatTransform=(key,raw)=>{const n=Number(raw)||0;
        if(key==='scale')return n.toFixed(2)+'x';
        if(key==='rotate')return (n>0?'+':'')+Math.round(n)+'°';
        return (n>0?'+':'')+Math.round(n)+'px';};
      for(const [key,label,min,max,step] of [['dx','水平位置',-400,400,1],['dy','垂直位置',-400,400,1],['scale','大小',0.3,3,0.01],['rotate','角度',-180,180,1]]){
        const field=el('label',undefined,xformRow,'wt-transform-field');
        const head=el('div',undefined,field,'wt-row wt-between');el('span',label,head);
        const valueText=el('b','',head,'wt-version-value');
        const input=el('input',undefined,field);input.type='range';input.min=min;input.max=max;input.step=step;
        let pendingXform=null,rafId=0;
        const flushXform=()=>{rafId=0;if(!pendingXform)return;const patch=pendingXform;pendingXform=null;try{d.atlas.setAccessoryTransform?.(patch,editId||undefined);}catch(e){notice.textContent=e.message;}};
        input.oninput=()=>{
          valueText.textContent=formatTransform(key,input.value);
          pendingXform={[key]:Number(input.value)};
          if(typeof window.requestAnimationFrame==='function'){if(!rafId)rafId=window.requestAnimationFrame(flushXform);}
          else flushXform();
        };
        xformControls[key]=input;xformValues[key]=valueText;
      }
      const presetRow=el('div',undefined,xform,'wt-controls');
      for(const [label,patch] of [['头顶',{dx:0,dy:-60,scale:1,rotate:0}],['左肩',{dx:-55,dy:15,scale:0.85,rotate:-10}],['右肩',{dx:55,dy:15,scale:0.85,rotate:10}]]){
        button(label,presetRow,()=>{try{d.atlas.setAccessoryTransform?.(patch,editId||undefined);paintTransform();paintSaved();}catch(e){notice.textContent=e.message;}});
      }
      button('归零',presetRow,()=>{try{d.atlas.resetAccessoryTransform?.(editId||undefined);paintTransform();paintSaved();}catch(e){notice.textContent=e.message;}});
      const xformActions=el('div',undefined,xform,'wt-controls');
      button('恢复默认',xformActions,()=>{try{d.atlas.resetAccessoryTransform?.(editId||undefined);paintTransform();paintSaved();}catch(e){notice.textContent=e.message;}});
      button('跟随当前挂饰',xformActions,()=>{editId=null;paintTransform();paintSaved();});
      const savedSection=el('div',undefined,xform,'wt-notes');el('h3','已保存的挂饰微调',savedSection);const savedList=el('div',undefined,savedSection);
      const savedRows=()=>d.atlas.listAccessoryTransforms?.()||[];
      function accessoryName(item){return item?String(item.asset_name||item.name||item.label||item.id||''):'';}
      function paintTransform(){
        const sel=d.atlas.selection?.value||{};
        const active=(d.atlas.enabled?.value&&Object.hasOwn(sel,'accessory'))?sel.accessory:(d.atlas.officialUser?.value?.accessory||null);
        const rows=savedRows();
        const editRow=editId?rows.find(r=>String(r.id)===String(editId)):null;
        const activeId=active&&active.id!==undefined?String(active.id):'';
        const activeRow=activeId?rows.find(r=>String(r.id)===activeId):null;
        const target=editId?editRow:(activeRow||d.atlas.accessoryTransform?.(null)||null);
        const row=target?{dx:Number(target.dx)||0,dy:Number(target.dy)||0,scale:Number(target.scale)||1,rotate:Number(target.rotate)||0}:{dx:0,dy:0,scale:1,rotate:0};
        for(const key of Object.keys(xformControls)){xformControls[key].value=row[key];if(xformValues[key])xformValues[key].textContent=formatTransform(key,row[key]);}
        const name=accessoryName(active)||'未选择挂饰';
        activeLabel.textContent='当前挂饰：'+name+(editId?' · 编辑中：'+((editRow&&editRow.name)||('#'+editId)):'');
      }
      let savedSignature=null;
      function paintSaved(){
        const rows=savedRows();
        const signature=rows.map(row=>[row.id,row.name,row.dx,row.dy,row.scale,row.rotate].join(':')).join('|');
        if(signature===savedSignature)return;
        savedSignature=signature;savedList.replaceChildren();
        if(!rows.length){el('div','还没有保存过挂饰微调',savedList,'wt-empty');return;}
        for(const row of rows){
          const item=el('div',undefined,savedList,'wt-version'),text=el('div',undefined,item);
          el('strong',row.name||('#'+row.id),text);
          el('div','水平 '+formatTransform('dx',row.dx)+' · 垂直 '+formatTransform('dy',row.dy)+' · 大小 '+formatTransform('scale',row.scale)+' · 角度 '+formatTransform('rotate',row.rotate),text,'wt-muted');
          button('加载编辑',item,()=>{editId=String(row.id);paintTransform();paintSaved();notice.textContent='正在编辑 '+(row.name||('#'+row.id));});
          button('删除',item,()=>{try{d.atlas.deleteAccessoryTransform?.(row.id);if(String(editId)===String(row.id))editId=null;notice.textContent='已删除 '+(row.name||('#'+row.id));savedSignature=null;paintTransform();paintSaved();}catch(e){notice.textContent=e.message;}});
        }
      }
      const tools=card();el('h3','已安装的资源包',tools);const summary=el('p','正在读取…',tools,'wt-muted');
      const actions=el('div',undefined,tools,'wt-controls');
      const importPack=button('导入 Mod ZIP',actions,importArchive,'wt-primary');button('重新扫描',actions,()=>refreshPacks());
      const dropInput=el('input',undefined,tools);dropInput.type='file';dropInput.accept='.zip';dropInput.hidden=true;
      const dropzone=el('div','拖拽 Mod .zip 到这里，或点击选择压缩包快速导入（支持最大 32MB）',tools,'wt-dropzone');
      dropzone.setAttribute('data-mod-dropzone','true');
      async function readBytes(file){
        if(typeof file?.arrayBuffer==='function')return new Uint8Array(await file.arrayBuffer());
        if(file?.bytes instanceof Uint8Array)return file.bytes;
        return new Promise((resolve,reject)=>{
          if(typeof window.FileReader!=='function')return reject(new Error('当前环境不支持读取文件'));
          const reader=new window.FileReader();
          reader.onload=()=>resolve(new Uint8Array(reader.result));
          reader.onerror=()=>reject(new Error('读取文件失败'));
          reader.readAsArrayBuffer(file);
        });
      }
      async function handleZipFile(file){
        if(!file)return;
        if(!String(file.name||'').toLowerCase().endsWith('.zip')){notice.textContent='只支持 .zip 格式的 Mod 资源包';return;}
        dropzone.textContent='正在读取并导入 '+file.name+'…';
        try{
          const bytes=await readBytes(file);
          if(bytes.byteLength>32*1024*1024)throw new Error('ZIP 文件超过 32MB 限制');
          const result=await d.atlas.importCustomResourceBytes(bytesToBase64(bytes),file.name);
          notice.textContent='已导入 '+result.name+' · '+result.item_count+' 项';
          await refreshPacks();
        }catch(e){notice.textContent='导入失败：'+e.message;}
        finally{dropzone.textContent='拖拽 Mod .zip 到这里，或点击选择压缩包快速导入（支持最大 32MB）';}
      }
      dropzone.onclick=()=>dropInput.click();
      dropInput.onchange=()=>{const f=dropInput.files?.[0];dropInput.value='';if(f)handleZipFile(f);};
      dropzone.addEventListener?.('dragover',e=>{e.preventDefault();dropzone.classList?.add('drag-over');});
      dropzone.addEventListener?.('dragleave',()=>dropzone.classList?.remove('drag-over'));
      dropzone.addEventListener?.('drop',e=>{e.preventDefault();dropzone.classList?.remove('drag-over');const f=e.dataTransfer?.files?.[0];if(f)handleZipFile(f);});

      const list=el('div',undefined,tools);
      const FRAME_LABELS={icon:'图标',preview:'预览',image:'主图',body1:'躯干 1',head1:'头部 1',body2:'躯干 2',head2:'头部 2',body3:'躯干 3'};
      function openLightbox(item,packName){
        activeLightboxCleanup?.();activeLightboxCleanup=null;
        const overlay=el('div',undefined,doc.body,'wt-lightbox');
        overlay.setAttribute('role','dialog');overlay.setAttribute('aria-modal','true');overlay.setAttribute('data-wuwa-interactive','1');
        const box=el('div',undefined,overlay,'wt-lightbox-box');
        const head=el('div',undefined,box,'wt-row wt-between');
        el('h3',(packName?packName+' · ':'')+item.name,head);
        const closeLb=()=>{doc.removeEventListener?.('keydown',onEsc);overlay.remove();activeLightboxCleanup=null;};
        const onEsc=e=>{if(e?.key==='Escape')closeLb();};
        doc.addEventListener?.('keydown',onEsc);
        activeLightboxCleanup=closeLb;
        button('关闭',head,closeLb,'wt-mod-remove');
        const assetsObj=item.assets&&typeof item.assets==='object'?item.assets:{icon:item.icon};
        const frames=el('div',undefined,box,'wt-lightbox-frames');
        for(const [slot,ref] of Object.entries(assetsObj)){
          const src=d.atlas.assetUrl(ref);
          if(!src)continue;
          const cardBox=el('div',undefined,frames,'wt-lightbox-frame');
          const img=el('img',undefined,cardBox);img.src=src;img.alt=slot;
          el('div',FRAME_LABELS[slot]||slot,cardBox,'wt-muted');
        }
        overlay.onclick=e=>{if(e?.target===overlay)closeLb();};
      }
      function paintMode(){paintTransform();paintSaved();}
      async function importArchive(){
        importPack.disabled=true;
        try{
          const path=await window.__TAURI_INTERNALS__.invoke('plugin:dialog|open',{options:{multiple:false,directory:false,filters:[{name:'Mod 资源包',extensions:['zip']}]}});
          if(!path)return;
          const result=await d.atlas.importCustomResources(path);
          notice.textContent='已导入 '+result.name+' · '+result.item_count+' 项';
          await refreshPacks();
        }catch(e){notice.textContent='导入失败：'+e.message;}
        finally{importPack.disabled=false;}
      }
      async function refreshPacks(){
        try{
          await d.atlas.prepare().catch(()=>{});
          const r=await d.atlas.request('/custom/status');
          const packs=r.packs||[];
          list.replaceChildren();
          summary.textContent=packs.length?('共 '+packs.length+' 个包 · '+r.atlas_count+' 项 · '+r.asset_count+' 张图片'):'还没有导入资源包；本地资源为空时直接使用官方图鉴。';
          if(r.error)el('p','Mod 叠加失败，已回退到官方图鉴：'+r.error,list,'wt-muted');
          if(!packs.length)el('div','点上方「导入 Mod ZIP」或拖拽压缩包；格式见 docs/MODS.md',list,'wt-empty');
          for(const pack of packs){
            const packOn=pack.enabled!==false;
            const box=el('div',undefined,list,'wt-mod-pack'+(packOn?'':' is-disabled')),head=el('div',undefined,box,'wt-row wt-between');
            const title=el('div',undefined,head);el('strong',pack.name,title);
            el('div',(pack.item_count||0)+' 项 · '+(pack.asset_count||0)+' 张图片'+(pack.region&&pack.region!=='ANY'?' · '+pack.region:'')+(packOn?'':' · 已停用'),title,'wt-muted');
            const packOps=el('div',undefined,head,'wt-row');
            const toggle=el('input',undefined,packOps);toggle.type='checkbox';toggle.checked=packOn;toggle.setAttribute('data-mod-toggle',pack.id);toggle.setAttribute('aria-label','启用或停用 '+pack.name);
            toggle.onchange=async()=>{try{await d.atlas.toggleCustomResource(pack.id,toggle.checked);notice.textContent=(toggle.checked?'已启用 ':'已停用 ')+pack.name;await refreshPacks();}catch(e){notice.textContent='切换失败：'+e.message;toggle.checked=packOn;}};
            button('移除',packOps,async()=>{try{await d.atlas.removeCustomResource(pack.id);notice.textContent='已移除 '+pack.name;await refreshPacks();}catch(e){notice.textContent='移除失败：'+e.message;}},'wt-mod-remove');
            const grid=el('div',undefined,box,'wt-mod-grid');
            for(const item of pack.items||[]){
              const cell=el('div',undefined,grid,'wt-mod-item'),src=d.atlas.assetUrl(item.icon);
              cell.title='点击查看大图与全帧预览';
              cell.onclick=()=>openLightbox(item,pack.name);
              if(src){const img=el('img',undefined,cell,'wt-mod-thumb');img.src=src;img.alt=item.name;img.loading='lazy';}
              else el('div',undefined,cell,'wt-mod-thumb');
              el('span',item.name,cell);el('em',item.type==='character'?'角色':item.type==='accessory'?'挂饰':'表情',cell,'wt-mod-type');
            }
          }
          paintMode();
        }catch(e){notice.textContent='读取 Mod 列表失败：'+e.message;}
      }
      paintMode();refreshPacks();

      const packagerWrap=el('details',undefined,tools,'wt-packager-details');
      packagerWrap.setAttribute('data-mod-packager','true');
      el('summary','一键打包与魔数校验 Mod ZIP（无需手写 JSON）',packagerWrap);
      const pk=el('div',undefined,packagerWrap,'wt-packager');
      const pkPackName=el('input',undefined,pk);pkPackName.type='text';pkPackName.placeholder='资源包名称（如：我的小可爱）';pkPackName.setAttribute('data-pk-pack-name','true');
      const pkRow=el('div',undefined,pk,'wt-row');
      const pkType=el('select',undefined,pkRow);pkType.setAttribute('data-pk-type','true');
      for(const [val,txt] of [['character','角色皮肤（需 1～2 张图）'],['accessory','挂饰（需 1 张图）'],['emote','表情（需 1 张图）']]){
        const opt=el('option',txt,pkType);opt.value=val;
      }
      const pkItemName=el('input',undefined,pkRow);pkItemName.type='text';pkItemName.placeholder='条目名称';pkItemName.style.flex='1';pkItemName.setAttribute('data-pk-item-name','true');
      const pkFilesInput=el('input',undefined,pk);pkFilesInput.type='file';pkFilesInput.multiple=true;pkFilesInput.accept='.png,.webp,.gif,.jpg,.jpeg';pkFilesInput.setAttribute('data-pk-files','true');
      const pkCheckList=el('div',undefined,pk,'wt-valid-list');
      let validatedAssets=[];
      async function runPackagerValidation(files){
        pkCheckList.replaceChildren();validatedAssets=[];
        const listFiles=Array.from(files||[]);
        if(!listFiles.length)return;
        for(const f of listFiles){
          try{
            const u8=await readBytes(f);
            const res=validateModImageBytes(u8,f.name);
            el('div',(res.ok?'✓ ':'✗ ')+f.name+'：'+res.message,pkCheckList,res.ok?'wt-valid-ok':'wt-valid-err');
            if(res.ok){
              const safeName=String(f.name||'img.png').replace(/[\\/:*?"<>|]/g,'_').replace(/\s+/g,'_');
              validatedAssets.push({fileName:safeName,bytes:u8});
            }
          }catch(e){el('div','✗ '+f.name+'：'+e.message,pkCheckList,'wt-valid-err');}
        }
      }
      pkFilesInput.onchange=()=>runPackagerValidation(pkFilesInput.files);
      function assembleModZip(){
        const packName=String(pkPackName.value||'').trim()||'自定义桌宠包';
        const kind=pkType.value||'character';
        const itemName=String(pkItemName.value||'').trim()||packName;
        if(!validatedAssets.length)throw new Error('请先选择并通过校验的图片文件');
        const entries=[
          {name:'manifest.json',data:utf8Bytes(JSON.stringify({schemaVersion:1,name:packName,region:'ANY'},null,2))},
        ];
        const assetsMap={};
        const usedNames=new Set();
        const uniquePath=orig=>{
          let candidate='assets/'+orig;
          let idx=1;
          while(usedNames.has(candidate)){candidate='assets/'+(idx++)+'_'+orig;}
          usedNames.add(candidate);
          return candidate;
        };
        const firstPath=uniquePath(validatedAssets[0].fileName);
        entries.push({name:firstPath,data:validatedAssets[0].bytes});
        if(kind==='character'){
          assetsMap.body1=firstPath;
          if(validatedAssets[1]){
            const secondPath=uniquePath(validatedAssets[1].fileName);
            entries.push({name:secondPath,data:validatedAssets[1].bytes});
            assetsMap.head1=secondPath;
          }else{
            assetsMap.head1=firstPath;
          }
          if(validatedAssets[2]){
            const thirdPath=uniquePath(validatedAssets[2].fileName);
            entries.push({name:thirdPath,data:validatedAssets[2].bytes});
            assetsMap.icon=thirdPath;
          }else{
            assetsMap.icon=firstPath;
          }
        }else{
          assetsMap.image=firstPath;
          assetsMap.icon=firstPath;
        }
        entries.splice(1,0,{name:'items.json',data:utf8Bytes(JSON.stringify({items:[{type:kind,name:itemName,assets:assetsMap}]},null,2))});
        return {zipBytes:buildStoreZip(entries),packName};
      }
      const pkActions=el('div',undefined,pk,'wt-controls');
      button('打包并下载 ZIP',pkActions,()=>{
        try{
          const {zipBytes,packName}=assembleModZip();
          const blob=typeof Blob==='function'?new Blob([zipBytes],{type:'application/zip'}):null;
          if(!blob)throw new Error('当前环境不支持生成下载 Blob');
          triggerDownload(packName+'.zip',blob);
          notice.textContent='已打包 '+packName+'.zip';
        }catch(e){notice.textContent='打包失败：'+e.message;}
      });
      button('打包并直接导入',pkActions,async()=>{
        try{
          const {zipBytes,packName}=assembleModZip();
          const result=await d.atlas.importCustomResourceBytes(bytesToBase64(zipBytes),packName+'.zip');
          notice.textContent='已打包并导入 '+result.name;
          await refreshPacks();
        }catch(e){notice.textContent='打包导入失败：'+e.message;}
      },'wt-primary');

      const backupCard=card();el('h3','预设与挂饰备份',backupCard);el('p','导出或还原本地套装预设（最多 20 套）、挂饰微调参数与收藏。',backupCard,'wt-muted');
      const backupActions=el('div',undefined,backupCard,'wt-controls');
      const backupInput=el('input',undefined,backupCard);backupInput.type='file';backupInput.accept='.json';backupInput.hidden=true;
      button('导出备份 JSON',backupActions,()=>{
        try{
          const data=d.atlas.exportBackup?.();
          const blob=typeof Blob==='function'?new Blob([JSON.stringify(data,null,2)],{type:'application/json'}):null;
          if(blob)triggerDownload('wuwatappo-backup.json',blob);
          notice.textContent='已导出备份（预设 '+(data?.localPresets?.length||0)+' 条）';
        }catch(e){notice.textContent='导出失败：'+e.message;}
      },'wt-primary');
      button('导入备份 JSON',backupActions,()=>backupInput.click());
      backupInput.onchange=async()=>{
        const f=backupInput.files?.[0];backupInput.value='';
        if(!f)return;
        try{
          let txt='';
          if(typeof f.text==='function')txt=await f.text();
          else{
            const raw=await readBytes(f);
            if(typeof TextDecoder==='function')txt=new TextDecoder().decode(raw);
            else{let bin='';for(let i=0;i<raw.length;i++)bin+=String.fromCharCode(raw[i]);txt=decodeURIComponent(escape(bin));}
          }
          const res=d.atlas.importBackup?.(txt);
          notice.textContent='已还原备份（预设 '+res.presets+' 条 · 挂饰微调 '+res.transforms+' 条）';
          paintMode();
        }catch(e){notice.textContent='导入备份失败：'+e.message;}
      };
      const captureCard=card();el('h3','OBS 桌宠绿幕',captureCard);el('p','仅在桌宠周围绘制绿幕背景，方便 OBS 色键抠像，不影响桌面其他区域。',captureCard,'wt-muted');
      const captureRow=el('div',undefined,captureCard,'wt-controls'),cb={};
      for(const [mode,label] of [['off','关闭'],['green','开启绿幕']])cb[mode]=button(label,captureRow,()=>{d.atlas.setCapture?.({mode});applyDashboardStyle();});
      captureButtons=cb;
      const lookCard=card();el('h3','面板外观',lookCard);el('p','面板背景图与透明度只保存在本机，会实时作用于控制台与官方面板。',lookCard,'wt-muted');
      const bgRow=el('div',undefined,lookCard,'wt-setting'),bgText=el('div',undefined,bgRow);el('h3','面板背景图',bgText);el('p','选择一张本地图片作为控制台与面板背景',bgText,'wt-muted');
      const bgControls=el('div',undefined,bgRow,'wt-row'),bgInput=el('input',undefined,bgControls);bgInput.type='file';bgInput.accept='image/*';bgInput.setAttribute('aria-label','面板背景图');
      const clearBg=button('清除背景图',bgControls,()=>{try{d.atlas.setCapture?.({panelBackground:''});bgInput.value='';applyDashboardStyle();}catch(e){notice.textContent=e.message;}});
      bgInput.onchange=()=>{const file=bgInput.files?.[0];if(!file)return;if(file.size>2*1024*1024){notice.textContent='背景图片过大，请选择 2 MB 以内的图片';return;}const reader=new FileReader();reader.onload=()=>{try{d.atlas.setCapture?.({panelBackground:String(reader.result||'')});applyDashboardStyle();}catch(e){notice.textContent=e.message;}};reader.readAsDataURL(file);};
      const opacityRow=el('label',undefined,lookCard,'wt-setting'),opacityText=el('div',undefined,opacityRow);el('h3','面板透明度',opacityText);
      const opacity=el('input',undefined,opacityRow);opacity.type='range';opacity.min=.35;opacity.max=1;opacity.step=.01;opacity.setAttribute('aria-label','面板透明度');opacity.oninput=()=>{d.atlas.setCapture?.({panelOpacity:Number(opacity.value)});applyDashboardStyle();};
      opacityInput=opacity;clearBgBtn=clearBg;
      applyDashboardStyle();
      renderView=()=>{applyDashboardStyle();paintMode();};
    }else if(key==='system'){
      const perfCard=card();
      el('h3','性能与省内存渲染',perfCard);
      el('p','只影响本机桌面渲染；低配或长期挂机时更省电、省内存。',perfCard,'wt-muted');
      const perfButtons={},perfFpsRow=el('div',undefined,perfCard,'wt-controls');
      for(const [fpsCap,label] of [[30,'30 FPS（省电）'],[60,'60 FPS（均衡）'],[0,'跟随屏幕']]){
        perfButtons[fpsCap]=button(label,perfFpsRow,()=>{try{d.atlas.setPerf?.({fpsCap});paintPerf();}catch(e){notice.textContent=e.message;}});
      }
      el('p','鼠标追踪频率：降低全局移动上报可显著减少后台内存与功耗（不影响打字与点击）',perfCard,'wt-muted');
      const perfMouseButtons={},perfMouseRow=el('div',undefined,perfCard,'wt-controls');
      for(const [mouseMoveMode,label] of [['powerSave','省电（仅悬停/拖动）'],['balanced','均衡（30 Hz）'],['smooth','流畅（60 Hz）']]){
        perfMouseButtons[mouseMoveMode]=button(label,perfMouseRow,()=>{try{d.atlas.setPerf?.({mouseMoveMode});paintPerf();}catch(e){notice.textContent=e.message;}});
      }
      const perfFields={};
      for(const [name,title,detail] of [['idlePause','空闲停帧','动作静止且菜单收起时暂停桌面动画循环，显著降低闲置功耗'],['reduceMotion','精简动画效果','跳过气泡/窗口过渡动画，减少高频重绘'],['hideMainPet','停止渲染桌面主角','隐藏主桌宠图层但保留后台点击与助手统计，大幅节省内存']]){
        const row=el('label',undefined,perfCard,'wt-setting'),text=el('div',undefined,row);el('h3',title,text);el('p',detail,text,'wt-muted');
        const input=el('input',undefined,row);input.type='checkbox';input.setAttribute('data-perf-setting','true');input.setAttribute('aria-label',title);
        input.onchange=()=>{try{d.atlas.setPerf?.({[name]:input.checked});paintPerf();}catch(e){notice.textContent=e.message;}};
        perfFields[name]=input;
      }
      function paintPerf(){
        const perf=d.atlas.perf?.value||{};
        const cap=[0,30,60].includes(Number(perf.fpsCap))?Number(perf.fpsCap):60;
        for(const [fps,btn] of Object.entries(perfButtons))btn.className=Number(fps)===cap?'wt-primary':'';
        const mouseMode=['powerSave','balanced','smooth'].includes(perf.mouseMoveMode)?perf.mouseMoveMode:'balanced';
        for(const [mode,btn] of Object.entries(perfMouseButtons))btn.className=mode===mouseMode?'wt-primary':'';
        for(const [name,input] of Object.entries(perfFields)){if(doc.activeElement===input)continue;input.checked=perf[name]===undefined?(name==='idlePause'):!!perf[name];}
      }
      paintPerf();
      const u=card();el('h3','版本与更新',u);const fields={};
      const versions=el('div',undefined,u,'wt-versions');
      const baseRow=el('div',undefined,versions,'wt-version'),baseText=el('div',undefined,baseRow);
      el('strong','当前版本（官方基底）',baseText);el('span','Kuro 官方客户端版本',baseText,'wt-muted');
      const baseValue=el('b','检测中…',baseRow,'wt-version-value');
      const modRow=el('div',undefined,versions,'wt-version'),modText=el('div',undefined,modRow);
      el('strong','当前安装版本',modText);el('span','本整合包已安装的发布版本',modText,'wt-muted');
      const modValue=el('b','检测中…',modRow,'wt-version-value');
      const remoteRow=el('div',undefined,versions,'wt-version'),remoteText=el('div',undefined,remoteRow);
      el('strong','GitHub 最新修改版',remoteText);el('span','本整合包能升级到的版本',remoteText,'wt-muted');
      const remoteValue=el('b','检测中…',remoteRow,'wt-version-value');
      const preRow=el('label',undefined,u,'wt-setting');const preText=el('div',undefined,preRow);
      el('h3','包含预发布版本',preText);el('p','关闭时只提醒正式版；打开后 alpha/beta 也算更新',preText,'wt-muted');
      const preBox=el('input',undefined,preRow);preBox.type='checkbox';preBox.setAttribute('aria-label','包含预发布版本');preBox.onchange=async()=>{await change({prerelease_updates:preBox.checked});installChecked=false;await checkCommunity();};fields.prerelease_updates=preBox;
      const updates=el('p','',u,'wt-notice');updates.style.margin='6px 0 0';
      // 下载/校验/解压/替换的实时进度：桌宠还活着时由本机服务写，重启后照样能读回来。
      const progress=el('div',undefined,u,'wt-progress');progress.hidden=true;
      const progressText=el('p','',progress,'wt-notice');
      const track=el('div',undefined,progress,'wt-track'),fill=el('span',undefined,track);
      const installActions=el('div',undefined,progress,'wt-controls');installActions.hidden=true;installActions.style.marginTop='8px';
      const installFallback=button('前往 GitHub 手动下载',installActions,openReleases);installFallback.setAttribute('data-install-github-fallback','true');
      progress.style.margin='4px 0 10px';
      const notes=el('section',undefined,u,'wt-notes');notes.hidden=true;
      el('h3','这次更新了什么',notes);
      const notesBody=el('div','',notes,'wt-notes-body');
      const actions=el('div',undefined,u,'wt-controls');
      button('打开 GitHub Releases',actions,openReleases);
      button('打开官方桌宠下载页',actions,openPetSite,'wt-primary');
      const check=button('检查更新',actions,checkCommunity);
      // 拿不到发布号就说「未知」，不要一直挂着「检测中」——那看着像还在等网络。
      withTimeout(d.atlas.request('/community/version',{}),'本机版本读取').then(r=>{modValue.textContent=r.current||'未知';}).catch(()=>{modValue.textContent=d.version||'未知';});
      withTimeout(d.atlas.request('/official/update-check',{}),'官方版本检查').then(paintOfficial).catch(e=>{baseValue.textContent='未知';updates.textContent='官方版本检查失败：'+e.message+'；不影响本机资源同步。';});
      // 官方清单偶尔会落后于我们已整合的基底（CDN 缓存或发布节奏差），
      // 这时说「已是最新（旧号）」会让人以为检查坏了，改成把两个号都摆出来。
      function versionParts(value){return String(value||'').split(/[.+-]/).map(n=>parseInt(n,10)||0).slice(0,3);}
      function compareVersion(a,b){const x=versionParts(a),y=versionParts(b);for(let i=0;i<3;i++){if(x[i]!==y[i])return x[i]-y[i];}return 0;}
      function paintOfficial(r){
        if(r?.error){
          baseValue.textContent=r.currentVersion||r.local||'未知';
          updates.textContent=r.message||('官方版本检查失败：'+r.error);
          return;
        }
        const remote=r.latestVersion||r.remote||'';
        const current=r.currentVersion||r.local||'未知';
        baseValue.textContent=current;
        const newer=r.updateAvailable===undefined?!!r.newer:!!r.updateAvailable;
        const older=r.remoteOlder===undefined?(!!remote&&compareVersion(remote,current)<0):!!r.remoteOlder;
        if(newer)updates.textContent='官方已发布 '+remote+'，当前基底 '+current+'。';
        else if(older)updates.textContent='官方清单当前是 '+remote+'，本包基底已跟进到 '+current+'。';
        else updates.textContent=remote?('官方基底已是最新（'+current+'）。'):'暂时无法确认官方最新版本。';
      }
      async function openReleases(){
        try{const r=await d.atlas.request('/official/releases',{});if(r&&r.ok===false)throw new Error(r.error||'打开失败');}
        catch(e){updates.textContent='打开 Releases 失败：'+e.message;}
      }
      async function openPetSite(){
        updates.textContent='正在打开官方桌宠下载页…';
        try{const r=await d.atlas.request('/official/pet-site',{});if(r&&r.ok===false)throw new Error(r.error||'打开失败');updates.textContent='已打开官方桌宠下载页：'+(r.url||'官方站点');}
        catch(e){updates.textContent='打开失败：'+e.message;}
      }
      async function checkCommunity(){
        check.disabled=true;
        try{
          updates.textContent='正在对比 GitHub 最新发布…';
          const r=await withTimeout(d.atlas.request('/community/update-check',{force:true}),'GitHub 版本检查');
          if(r.current)modValue.textContent=r.current;
          if(r.error){
            remoteValue.textContent='检查失败';
            updates.textContent=r.message||('检查更新失败：'+r.error);
          }else if(r.latest){
            remoteValue.textContent=r.latest;
            if(r.updateAvailable){updates.textContent='发现新版本 '+r.latest+'（当前 '+r.current+'）。';confirmUpdate(r);}
            else updates.textContent='已是最新版本 '+r.current;
          }else{
            remoteValue.textContent='暂无发布';
            updates.textContent=r.message||'GitHub 上还没有已发布的安装包。';
          }
          // 检查更新的响应里也带说明正文（Windows 是 /update/status，macOS 与社区检查走 update-check），
          // 两种命名都认，免得两端各写一套字段名。
          paintNotes(r.release_notes||r.releaseNotes);
        }catch(e){updates.textContent='检查更新失败：'+e.message;}
        finally{check.disabled=false;}
      }
      function paintNotes(text){
        const body=String(text||'').trim();
        if(!body||body===notesBody.textContent){return;}
        notesBody.textContent=body;notes.hidden=false;
      }
      function paintInstall(v){
        if(!v||!v.phase){progress.hidden=true;installActions.hidden=true;return;}
        progress.hidden=false;
        const failed=v.phase==='failed';
        const pct=failed?0:Math.max(0,Math.min(100,Number(v.percent)||0));
        fill.style.width=pct+'%';
        progressText.textContent=failed?(v.message||'自动更新失败，可前往 GitHub 手动下载覆盖安装。'):((v.message||'正在更新…')+(v.phase==='download'&&pct<=2?'':' · '+pct.toFixed(0)+'%'));
        installActions.hidden=!failed;
        if(v.phase==='complete'||failed){window.clearInterval(installTimer);installTimer=null;}
      }
      let installChecked=false;
      async function pollInstall(){
        if(closed||tab!=='system'){window.clearInterval(installTimer);installTimer=null;return;}
        try{
          const r=await d.atlas.request('/update/status',{});
          paintInstall(r.installation);
          if(r.github_version){remoteValue.textContent=r.github_version;modValue.textContent=r.current||modValue.textContent;}
          else if(r.error){
            if(remoteValue.textContent==='检测中…'||remoteValue.textContent==='未检查')remoteValue.textContent='检查失败';
            if(!updates.textContent||updates.textContent==='正在对比 GitHub 最新发布…')updates.textContent=r.message||('检查更新失败：'+r.error);
          }else if(r.checked_at){
            if(remoteValue.textContent==='检测中…'||remoteValue.textContent==='未检查')remoteValue.textContent='暂无发布';
          }else if(remoteValue.textContent==='检测中…')remoteValue.textContent='未检查';
          paintNotes(r.release_notes);
          // 打开更新页时补一次联网检查，否则 release_notes 和远端版本号都是空的。
          if(!r.checked_at&&!installChecked){
            installChecked=true;
            d.atlas.request('/update/check',{}).then(pollInstall).catch(()=>{
              if(remoteValue.textContent==='检测中…')remoteValue.textContent='未检查';
            });
          }
        }catch{}
      }
      function confirmUpdate(r){
        const gate=el('section',undefined,doc.body,'wt-gate');gate.setAttribute('role','alertdialog');gate.setAttribute('aria-modal','true');gate.setAttribute('data-wuwa-interactive','1');
        const box=el('article',undefined,gate);el('h2','发现新版本',box);
        el('p','当前整合版 '+r.current+'，GitHub 最新发布 '+r.latest+'。',box);
        el('p','更新会保留账号、图鉴缓存与已导入的 Mod 资源包。',box,'wt-muted');
        const row=el('div',undefined,box,'wt-controls'),status=el('p','',box,'wt-notice');
        const github=()=>{gate.remove();openReleases();};
        // 只有服务端明确说这个发布带原地升级包时才给「一键更新」；
        // 其余情况（macOS 版、发布里没 zip、下载校验失败）都退回跳 GitHub 下载安装包。
        if(r.installable){
          const install=button('一键更新',row,async()=>{
            install.disabled=true;status.textContent='正在启动更新任务…';
            try{
              const res=await d.atlas.request('/update/install',{});
              gate.remove();
              if(tab!=='system')showTab('system');
              paintInstall({phase:'download',percent:2,message:res.message||'已开始后台下载并校验安装包…'});
              window.clearInterval(installTimer);
              installTimer=window.setInterval(pollInstall,800);
              pollInstall();
            }catch(e){
              if(String(e?.message||'').includes('更新正在进行中')){
                gate.remove();
                if(tab!=='system')showTab('system');
                window.clearInterval(installTimer);
                installTimer=window.setInterval(pollInstall,800);
                pollInstall();
                return;
              }
              status.textContent='程序内更新失败：'+e.message+'。可以改为下载安装包覆盖安装。';
              install.disabled=false;
              if(!row.querySelector('[data-github-fallback]')){const fallback=button('前往 GitHub 下载',row,github);fallback.setAttribute('data-github-fallback','true');}
            }
          },'wt-primary');
          button('前往 GitHub 下载',row,github);
        }else{
          el('p',r.installableReason||'当前系统或这个发布不支持程序内更新，将打开 GitHub Releases 下载安装包。',box,'wt-muted');
          button('前往 GitHub 下载',row,github,'wt-primary');
        }
        button('稍后',row,()=>gate.remove());
      }
      const sync=card();el('h3','本机素材资源',sync);el('p','本地素材只影响本机显示与装扮；官方背包、联机、登录、点数、开箱和版本检查仍使用原账号。',sync,'wt-muted');button('检查并同步素材缓存',sync,async()=>{try{const r=await d.atlas.request('/sync',{force:true});notice.textContent=r.status==='running'?'素材缓存正在后台同步':'同步请求已提交';}catch(e){notice.textContent=e.message;}});
      const obsCard=card();obsCard.setAttribute('data-obs-widget-card','true');
      el('h3','OBS 透明直播挂件（420×140）',obsCard);
      el('p','实时展示当前角色、今日点击、实时/峰值 APM 与摸鱼称号。在 OBS 添加「浏览器」源并填入下方地址即可。',obsCard,'wt-muted');
      let obsTheme='dark';
      const obsThemes=el('div',undefined,obsCard,'wt-controls'),obsThemeBtns={};
      const obsRow=el('div',undefined,obsCard,'wt-row wt-obs-url');obsRow.style.marginTop='10px';
      const obsUrlInput=el('input',undefined,obsRow);obsUrlInput.type='text';obsUrlInput.readOnly=true;obsUrlInput.style.flex='1';obsUrlInput.setAttribute('data-obs-url','true');obsUrlInput.placeholder='正在读取挂件地址…';
      button('复制地址',obsRow,async()=>{
        if(!obsUrlInput.value){notice.textContent='挂件地址暂未就绪';return;}
        const ok=await copyToClipboard(obsUrlInput.value);
        notice.textContent=ok?'已复制 OBS 挂件地址（建议宽高 420×140）':'复制失败，请手动全选复制';
      },'wt-primary');
      async function loadObsUrl(theme){
        obsTheme=theme||'dark';
        for(const [k,b] of Object.entries(obsThemeBtns))b.className=k===obsTheme?'wt-primary':'';
        try{
          const res=await d.getObsWidget?.(obsTheme);
          obsUrlInput.value=res?.url||'';
          if(!res?.url)obsUrlInput.placeholder='当前服务暂未提供挂件地址';
        }catch(e){obsUrlInput.placeholder='读取失败：'+e.message;}
      }
      for(const [k,label] of [['dark','深色半透明'],['light','浅色奶油'],['minimal','极简透明']]){
        obsThemeBtns[k]=button(label,obsThemes,()=>loadObsUrl(k));
      }
      loadObsUrl('dark');
      renderView=()=>{
        paintPerf();
        if(doc.activeElement!==preBox&&value?.settings)preBox.checked=!!value.settings.prerelease_updates;
        pollInstall();
        if(!installTimer)installTimer=window.setInterval(pollInstall,2000);
      };
    }
    if(value)paint();
  }
  function paint(){if(!value||closed||pending)return;setBadge();renderView();}
  async function refresh(){if(closed||refreshing||pending)return;refreshing=true;try{const next=await d.getState();if(!pending){value=next;paint();}}catch(e){notice.textContent='连接失败：'+e.message;}finally{refreshing=false;}}
  showTab(resolveTab(d.initialTab)||'overview');refresh();checkOfficialNotice();officialTimer=window.setInterval(checkOfficialNotice,8*3600*1000);timer=window.setInterval(refresh,2000);root.focus();
  return {close,focus:()=>root.focus(),showTab:key=>{const next=resolveTab(key);if(next)showTab(next);},currentTab:()=>tab};
}
