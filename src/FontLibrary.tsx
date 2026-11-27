import {manageSubscriptions} from './event-subscriptions';
import {PostScriptFilename} from './PostScriptFilename';
import {FontNames} from './FontNames';
import {Specimen} from './Specimen';
import {Hinting} from './Hinting';
import {ColorFonts} from './ColorFonts';
import type {ColorInfo} from './ColorFonts';
import {Variations} from './Variations';
import {woff2Labels} from './woff2-i18n';
import {BatchConversion,batchLabels} from './BatchConversion';
import {fontOutputFormats} from './FontExport';
import {useCallback,useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {IconButton} from './Panel';
import {Icon} from './icons';
import {libraryMessages,libraryError} from './library-i18n';
import type {LibraryKey} from './library-i18n';
import type {LibraryContext} from './types';
import {listen} from '@tauri-apps/api/event';
import {messages} from './i18n';
const outputLabels={en:{original:'Original file',convert:'Convert'},ja:{original:'元ファイルを出力',convert:'変換'},zh_cn:{original:'导出原文件',convert:'转换'}};
type Entry={id:number;family:string;family_ja:string|null;style_ja:string|null;style:string;format:string;cid:boolean;path:string;index:number;source:string;glyphs:number;variable:boolean;color:ColorInfo|null;outline:boolean};
type Page={entries:Entry[];locations:{source:string;path:string;status:string}[];managed:{id:string;family:string;active:boolean}[];total:number;page:number;skipped:number;truncated:boolean;platform:string};
export function FontLibrary(){
  const [state,setState]=useState<LibraryContext|null>(null);
  const [error,setError]=useState('');
  const [retry,setRetry]=useState(0);
  useEffect(()=>{
    let alive=true;
    let request=0;
    const refresh=async()=>{
      const id=++request;
      try{
        const context=await invoke<LibraryContext>('library_context');
        if(alive&&id===request){setState(context);setError('');}
      }catch(error){if(alive&&id===request)setError(String(error));}
    };
    const unsubscribe=manageSubscriptions(
      [listen('state-changed',()=>void refresh())],
      ()=>void refresh(),
      error=>setError(String(error)),
    );
    return()=>{alive=false;unsubscribe();};
  },[retry]);
  const locale=state?.workspace.locale??'ja';
  useEffect(()=>{document.documentElement.lang=locale==='zh_cn'?'zh-CN':locale;},[locale]);
  if(!state)return <div className="startup" role={error?'alert':'status'}>
    {error||messages[locale].loading}
    {error&&<button onClick={()=>{setError('');setRetry(n=>n+1);}}>{messages[locale].retry}</button>}
  </div>;
  return <LibraryContent state={state}/>;
}

function LibraryContent({state}:{state:LibraryContext}){
  const t=(key:LibraryKey)=>libraryMessages[state.workspace.locale][key];
  const output=outputLabels[state.workspace.locale];
  const familyName=(font:Entry)=>state.workspace.locale==='ja'?(font.family_ja||font.family):font.family;
  const styleName=(font:Entry)=>state.workspace.locale==='ja'?(font.style_ja||font.style):font.style;
  const [postscriptName,setPostscriptName]=useState(false);
  const [format,setFormat]=useState('ttf');
  const [data,setData]=useState<Page|null>(null);const [query,setQuery]=useState('');const [source,setSource]=useState('');const [page,setPage]=useState(0);const [selected,setSelected]=useState<Set<number>>(new Set());const [initialized,setInitialized]=useState(false);const [busy,setBusy]=useState(true);const [error,setError]=useState('');const [done,setDone]=useState(false);
  const [batchRunning,setBatchRunning]=useState(false);const disabled=busy||batchRunning;const bt=batchLabels[state.workspace.locale];const anchor=useRef<number|null>(null);
  const request=useRef(0);const initial=useRef<Promise<unknown>|null>(null);
  const load=useCallback(async()=>{const n=++request.current;const result=await invoke<Page>('font_library_query',{query,source,page});if(n===request.current){setData(result);}},[query,source,page]);
  useEffect(()=>{initial.current??=invoke('font_library_action',{operation:{type:'scan'}});let alive=true;void initial.current.then(()=>{if(alive){setInitialized(true);setBusy(false);}},e=>{if(alive){setBusy(false);setError(String(e));}});return()=>{alive=false;};},[]);
  useEffect(()=>{if(initialized)void load().catch(e=>setError(String(e)));return()=>{request.current++;};},[initialized,load]);

  const act=async(operation:Record<string,unknown>)=>{setBusy(true);setError('');setDone(false);try{await invoke('font_library_action',{operation});await load();setDone(true);}catch(e){setError(String(e)==='font_batch_limit'?bt.limit:String(e));}finally{setBusy(false);}};
  const current=selected.size===1?data?.entries.find(e=>selected.has(e.id)):undefined;
  const select=(id:number,toggle:boolean,range:boolean)=>{const previous=anchor.current;setSelected(old=>{const next=new Set(toggle||range?old:[]);const entries=data?.entries||[];const from=entries.findIndex(e=>e.id===previous);const to=entries.findIndex(e=>e.id===id);if(range&&from>=0&&to>=0){for(const e of entries.slice(Math.min(from,to),Math.max(from,to)+1))next.add(e.id);}else if(toggle&&next.has(id))next.delete(id);else next.add(id);return next;});anchor.current=id;};
  const help=(key:LibraryKey)=><span className="panel-help" tabIndex={0} role="img" aria-label={t(key)} title={t(key)}><Icon name="info"/></span>;
  return <div className="font-library">
    <header className="library-header"><img src="/app-icon.svg" alt=""/><strong>{t('library')}</strong><Specimen state={state} disabled={disabled}/><FontNames state={state} disabled={disabled}/>{help('help')}<span>{data?.platform}</span><IconButton icon="power" label={t('systemManager')} disabled={disabled} onClick={()=>void act({type:'system_manager'})}/><IconButton icon="popout" label={t('adobeManager')} disabled={disabled||data?.platform==='linux'} onClick={()=>void act({type:'adobe_manager'})}/><IconButton icon="upload" label={t('install')} disabled={disabled||!state.family.trim()} onClick={()=>void act({type:'install',family:state.family})}/><IconButton icon="refresh" label={t('scan')} disabled={disabled} onClick={()=>{setSelected(new Set());anchor.current=null;void act({type:'scan'});}}/><IconButton icon="contour" label={t('applyCmap')} disabled={disabled} onClick={()=>void act({type:'apply_cmap'})}/><IconButton icon="folder" label={t('choose')} disabled={disabled} onClick={()=>void act({type:'choose'}).then(()=>{setQuery('');setSource('file');setPage(0);})}/></header>
    <div className="library-content"><aside className="library-sidebar"><nav>{(['','user','system','adobe','file','managed'] as const).map(s=><button key={s} className={source===s?'active':''} disabled={disabled} onClick={()=>{setSource(s);setPage(0);}}><Icon name={s==='managed'?'power':'library'}/>{t((s||'all') as LibraryKey)}</button>)}</nav><div className="library-locations">{data?.locations.map((l,index)=><div key={l.path}><div><b>{t(l.source as LibraryKey)}</b><span title={l.status}>{t(l.status as LibraryKey)}</span><IconButton icon="folder" label={t('folder')} disabled={disabled||l.status==='missing'||l.status==='unreadable'} onClick={()=>void act({type:'reveal',location:index})}/></div><small title={l.path}>{l.path}</small></div>)}{data?.platform==='linux'&&<span className="panel-help" title={t('noAdobe')} tabIndex={0}><Icon name="info"/></span>}</div></aside>
      <main className="library-main"><label className="search"><Icon name="search"/><input aria-label={t('search')} placeholder={t('search')} disabled={disabled} value={query} onChange={e=>{setQuery(e.target.value);setPage(0);}}/></label>
        {source==='managed'?<div className="library-list">{data?.managed.map(f=><div key={f.id} className="managed-font"><div><strong>{f.family}</strong><small>{f.id.slice(0,12)}</small></div><IconButton icon="power" label={t(f.active?'disable':'enable')} active={f.active} disabled={disabled} onClick={()=>void act({type:'activate',id:f.id,active:!f.active})}/></div>)}{!data?.managed.length&&<p className="empty">{t('empty')}</p>}{help('manageHelp')}</div>:<div className="library-list" aria-busy={disabled}>{data?.entries.map(e=><div className="library-row" key={e.id}><input type="checkbox" aria-label={`${bt.selected}: ${familyName(e)} ${styleName(e)} · ${e.format} #${e.index}`} checked={selected.has(e.id)} disabled={disabled} onChange={()=>select(e.id,true,false)}/><button className={`library-font ${selected.has(e.id)?'current':''}`} key={e.id} disabled={disabled} onClick={event=>select(e.id,event.metaKey||event.ctrlKey,event.shiftKey)} aria-pressed={selected.has(e.id)} title={e.path}><span className="font-sample" style={{fontFamily:`${JSON.stringify(e.family)},sans-serif`}}>Aa</span><span className="font-details"><strong>{familyName(e)}</strong><small>{styleName(e)||'Regular'} · {e.format} · {e.glyphs} {t('glyphs')} · {t(e.variable?'variable':'static')}{e.color?` · ${e.color.formats.join(' / ')}`:''}</small></span><span className="source-label">{t(e.source as LibraryKey)}</span></button></div>)}{!busy&&!data?.entries.length&&<p className="empty">{t('empty')}</p>}</div>}
        {source!=='managed'&&<footer className="library-selection"><span title={current?.path}>{selected.size?`${bt.selected}: ${selected.size}${current?` · ${familyName(current)}`:''}`:t('selected')}</span><IconButton icon="pen" label={t('importFont')} disabled={disabled||!current?.outline||!!current?.color} onClick={()=>current&&void act({type:'import',id:current.id})}/><IconButton icon="check" label={bt.page} disabled={disabled||!data?.entries.length} onClick={()=>setSelected(old=>new Set([...old,...(data?.entries.map(e=>e.id)||[])]))}/><IconButton icon="close" label={bt.clear} disabled={disabled||!selected.size} onClick={()=>setSelected(new Set())}/><span className="panel-help" tabIndex={0} title={bt.help} aria-label={bt.help}><Icon name="info"/></span><div className="glyph-pages"><button disabled={!data||data.page===0||disabled} aria-label={t('previous')} onClick={()=>setPage((data?.page||0)-1)}>‹</button><span>{(data?.page||0)+1} / {Math.max(1,Math.ceil((data?.total||0)/64))}</span><button disabled={!data||(data.page+1)*64>=data.total||disabled} aria-label={t('next')} onClick={()=>setPage((data?.page||0)+1)}>›</button></div></footer>}
        {source!=='managed'&&<section className="library-output" aria-label={t('selected')}>
          <button className="library-output-button" title={t('copy')} disabled={disabled||!current} onClick={()=>current&&void act({type:'copy',id:current.id,postscript_name:postscriptName})}><Icon name="download"/>{output.original}</button>
          {current&&['TrueType','OpenType CFF','OpenType CID-CFF','OpenType CFF2','CFF','CID-CFF','Type 1 PFB','Type 1 PFA / PostScript'].includes(current.format)&&<Hinting postscriptName={postscriptName} key={`hint-${current.id}`} id={current.id} state={state} disabled={disabled}/>} {current?.color&&<ColorFonts postscriptName={postscriptName} key={current.id} id={current.id} state={state} disabled={disabled}/>} {current?.variable&&!current.color&&<Variations postscriptName={postscriptName} key={current.id} id={current.id} state={state} disabled={disabled}/>}<span className="library-output-divider"/>
          <label className="library-output-format"><Icon name="refresh"/><select aria-label={t('outputFormat')} value={format} disabled={disabled} onChange={e=>setFormat(e.target.value)}>{fontOutputFormats.map(([value,label])=><option key={value} value={value}>{value==='woff2'?woff2Labels[state.workspace.locale].label:label}</option>)}</select></label>
          <button className="library-output-button" title={t('convert')} disabled={disabled||!current?.outline||!!current?.color} onClick={()=>current&&void act({type:'convert',id:current.id,format,postscript_name:postscriptName})}><Icon name="refresh"/>{output.convert}</button>
          <BatchConversion onMissing={ids=>{if(ids.length)setSelected(previous=>new Set([...previous].filter(id=>!ids.includes(id))));}} postscriptName={postscriptName} ids={[...selected]} format={format} locale={state.workspace.locale} onRunning={setBatchRunning} disabled={busy}/>
          <PostScriptFilename locale={state.workspace.locale} checked={postscriptName} onChange={setPostscriptName} disabled={disabled}/>
          {help('exportHelp')}
        </section>}
      </main></div>
    <footer className={`library-status ${error?'has-error':''}`} role={error?'alert':'status'}><span>{error?(libraryError(error)?t(libraryError(error)!):`${t('failure')}: ${error}`):busy?t('loading'):done?t('done'):`${data?.total||0}`}</span><span title={t('mappingHelp')}>{[state.cid_system?`${state.cid_system.registry}-${state.cid_system.ordering}-${state.cid_system.supplement}`:'',state.unencoded?`${t('unencoded')}: ${state.unencoded}`:'',data?.truncated?t('limit'):'',data?.skipped?`${t('skipped')}: ${data.skipped}`:''].filter(Boolean).join(' · ')}</span></footer>
  </div>;
}
