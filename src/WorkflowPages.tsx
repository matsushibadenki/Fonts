import {collectGlyphIssues,filterGlyphIssues,preflightFilters,preflightLabels,preflightPageSize,type PreflightFilter,type PreflightPosition,type PreflightRequest} from './preflight';
import {useMemo,useState,useRef,useEffect,useDeferredValue} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {proofCommand,proofError} from './ProofControls';
import {Kerning} from './Kerning';
import {Icon} from './icons';
import {messages} from './i18n';
import {fontEditMessages} from './font-edit-i18n';
import {libraryMessages} from './library-i18n';
import {glyphLabel,matchesGlyph,unicodeCode} from './unicode';
import {GlyphThumbnail} from './GlyphThumbnail';
import type {Edit,Snapshot} from './types';

const labels={
 en:{workflow:'Workflow',select:'Find glyph',current:'Current glyph',characters:'Encoded characters',reviewed:'Reviewed glyphs',outlined:'Glyphs with outlines',check:'Font overview'},
 ja:{workflow:'制作工程',select:'文字を検索',current:'選択中の文字',characters:'Unicode割当数',reviewed:'確認済み字形',outlined:'輪郭のある字形',check:'書体の確認'},
 zh_cn:{workflow:'制作流程',select:'查找字形',current:'当前字形',characters:'已编码字符',reviewed:'已检查字形',outlined:'有轮廓的字形',check:'字体概览'},
};
export const workflowLabels=labels;
const spacingLabels={
  en:{left:'Left bearing',right:'Right bearing',height:'Outline height',help:'Drag the blue handles to change the left bearing, right bearing, or height. Height scales around the baseline. Close sample preview to adjust the glyph.'},
  ja:{left:'左の余白',right:'右の余白',height:'字形の高さ',help:'青いハンドルをドラッグして左の余白・右の余白・高さを調整できます。高さはベースラインを基準に拡縮します。試し組みを閉じると字形を調整できます。'},
  zh_cn:{left:'左边距',right:'右边距',height:'字形高度',help:'拖动蓝色手柄可调整左边距、右边距或高度。以基线为基准缩放高度。关闭试排后可调整字形。'},
};

function GlyphSpacing({state,edit}:{state:Snapshot;edit:(action:Edit)=>Promise<void>}) {
  if(!state.spacing_bounds)return null;
  const [min,max]=state.spacing_bounds;
  const labels=spacingLabels[state.workspace.locale];
  const values={left:min[0],right:state.advance-max[0],height:max[1]-min[1]};
  const apply=fontEditMessages[state.workspace.locale].apply;
  const disabled=state.proof.active||!!state.pen_points||state.image_editing||!!state.snippets.placement||values.height<=0;
  return <form className="glyph-spacing-form" key={`${state.glyph}-${state.revision}`}
    onSubmit={event=>{
      event.preventDefault();
      if(disabled)return;
      const fields=new FormData(event.currentTarget);
      const value=(key:keyof typeof values)=>{
        const input=String(fields.get(key));
        return input===values[key].toFixed(3)?values[key]:Number(input);
      };
      void edit({type:'adjust_spacing',id:state.glyph,revision:state.revision,
        left:value('left'),right:value('right'),height:value('height')});
    }}>
    <fieldset disabled={disabled}>
      {(Object.keys(values) as (keyof typeof values)[]).map(key=><label key={key}>
        {labels[key]}<input required type="number" step="any" name={key}
          min={key==='height'?0.001:-1000000} max={1000000} defaultValue={values[key].toFixed(3)}/>
      </label>)}
      <div className="glyph-spacing-actions">
        <span className="panel-help" role="img" tabIndex={0} title={labels.help} aria-label={labels.help}><Icon name="info"/></span>
        <button type="submit" title={apply} aria-label={apply}><Icon name="check"/></button>
      </div>
    </fieldset>
  </form>;
}

export function SpacingPage({state,edit,onError}:{state:Snapshot;edit:(action:Edit)=>Promise<void>;onError:(error:string)=>void}){
 const t=messages[state.workspace.locale],l=labels[state.workspace.locale];
 const [search,setSearch]=useState('');
 const [preparing,setPreparing]=useState(false);
 const options=useMemo(()=>state.glyphs.filter(g=>matchesGlyph(g,search.trim())).slice(0,100),[state.glyphs,search]);
 const current=state.glyphs.find(g=>g.id===state.glyph);
 const choices=current&&!options.some(g=>g.id===current.id)?[current,...options]:options;
 const label=(g:Snapshot['glyphs'][number])=>g.codepoints.length?glyphLabel(g.character):g.name;
 return <aside className="workflow-spacing" aria-label={t.space}>
  <div className="workflow-spacing-heading"><h1>{t.space}</h1><button type="button" disabled={preparing} aria-pressed={state.proof.active&&!state.proof.color} title={t.test} aria-label={t.test} onClick={()=>{setPreparing(true);void proofCommand(state,state.proof.active&&!state.proof.color?{type:'close'}:{type:'prepare',settings:state.proof.settings}).then(()=>onError('')).catch(e=>onError(proofError(state,String(e)))).finally(()=>setPreparing(false));}}><Icon name="eye"/></button></div>
  <label>{l.select}<input type="search" value={search} onChange={e=>setSearch(e.target.value)}/></label>
  <label>{l.current}<select value={state.glyph} onChange={e=>void edit({type:'select_glyph',id:Number(e.target.value)})}>{choices.map(g=><option key={g.id} value={g.id}>{label(g)} · #{g.id}</option>)}</select></label>
  <form key={`${state.epoch}-${state.glyph}-${state.advance}`} onSubmit={e=>{e.preventDefault();const value=Number(new FormData(e.currentTarget).get('advance'));if(value!==state.advance)void edit({type:'advance',id:state.glyph,revision:state.revision,value});}}>
   <label>{t.advance}<input name="advance" type="number" required min={0} max={65535} step="any" defaultValue={state.advance}/></label>
   <button type="submit" title={fontEditMessages[state.workspace.locale].apply} aria-label={fontEditMessages[state.workspace.locale].apply}><Icon name="check"/></button>
  </form>
  <GlyphSpacing state={state} edit={edit}/>
  <button type="button" className={`review-button ${state.reviewed?'is-reviewed':''}`} onClick={()=>void edit({type:'review',id:state.glyph,revision:state.revision})}><Icon name="check"/>{t[state.reviewed?'reviewed':'review']}</button>
  <Kerning key={`${state.epoch}-${state.glyph}`} state={state} edit={action=>invoke('edit',{epoch:state.epoch,action})}/>
 </aside>;
}
function GlyphIssues({state,onGlyph,locked,request}:{
  state:Snapshot;
  onGlyph:(id:number,position:PreflightPosition)=>void;
  locked:boolean;
  request:PreflightRequest|null;
}) {
  const t=preflightLabels[state.workspace.locale];
  const [filterChoice,setKind]=useState<PreflightFilter|null>(request?.filter??null);
  const [page,setPage]=useState(request?.page??0);
  const [query,setQuery]=useState(request?.query??'');
  const deferredQuery=useDeferredValue(query);
  const issues=useMemo(()=>collectGlyphIssues(state.glyphs),[state.glyphs]);
  const kind=filterChoice??preflightFilters.find(filter=>issues[filter].length>0)??'open';
  const category=issues[kind];
  const rows=useMemo(()=>filterGlyphIssues(category,deferredQuery),[category,deferredQuery]);
  const pageSize=preflightPageSize;
  const lastPage=Math.max(0,Math.ceil(rows.length/pageSize)-1);
  const visiblePage=Math.min(page,lastPage);

  const section=useRef<HTMLElement>(null);
  useEffect(()=>{
    if(request)section.current?.focus();
  },[request]);

  return <section ref={section} tabIndex={-1} className="workflow-preflight" aria-label={t.title}>
    <h3>{t.title}</h3>
    {preflightFilters.every(filter=>issues[filter].length===0) ? <p>{t.clear}</p> : <>
      <div className="preflight-filters">
        {preflightFilters.map(filter=><button type="button" key={filter}
          aria-pressed={kind===filter} onClick={()=>{setKind(filter);setPage(0);}}>
          {t[filter]} · {issues[filter].length.toLocaleString()}
        </button>)}
      </div>
      <label className="search preflight-search"><Icon name="search"/>
        <input type="search" aria-label={t.search} placeholder={t.search} value={query}
          onChange={event=>{setQuery(event.target.value);setPage(0);}}/>
      </label>
      {locked&&<p role="status">{t.locked}</p>}
      {!rows.length&&query.trim()&&<p role="status">{t.noMatches}</p>}
      <ul>{rows.slice(visiblePage*pageSize,(visiblePage+1)*pageSize).map(glyph=><li key={glyph.id}>
        <button type="button" disabled={locked||query!==deferredQuery} onClick={()=>onGlyph(glyph.id,{filter:kind,page:visiblePage,query})}>
          <GlyphThumbnail key={`${state.epoch}-${state.revision}`} glyph={glyph} epoch={state.epoch}
            revision={state.revision} locale={state.workspace.locale}/>
          <span className="preflight-glyph-label">
            <span>{glyph.codepoints.length?glyphLabel(glyph.character):glyph.name} · #{glyph.id}</span>
            <small>{[...glyph.codepoints.map(unicodeCode),...(glyph.cid!=null?[`CID ${glyph.cid}`]:[])].join(' · ')}</small>
          </span>
          <Icon name="pen"/>
        </button>
      </li>)}</ul>
      {lastPage>0&&<div className="glyph-pages">
        <button type="button" aria-label={t.previous} disabled={visiblePage===0} onClick={()=>setPage(visiblePage-1)}>‹</button>
        <span>{visiblePage+1} / {lastPage+1}</span>
        <button type="button" aria-label={t.next} disabled={visiblePage===lastPage} onClick={()=>setPage(visiblePage+1)}>›</button>
      </div>}
    </>}
  </section>;
}

export function FinishPage({state,onProperties,onExport,onGlyph,navigationLocked,preflightRequest}:{state:Snapshot;onProperties:()=>void;onExport:()=>void;onGlyph:(id:number,position:PreflightPosition)=>void;navigationLocked:boolean;preflightRequest:PreflightRequest|null}){
 const t=messages[state.workspace.locale],l=labels[state.workspace.locale],m=fontEditMessages[state.workspace.locale];
 const stats=useMemo(()=>state.glyphs.reduce((a,g)=>({encoded:a.encoded+g.codepoints.length,reviewed:a.reviewed+Number(g.reviewed),outlined:a.outlined+Number(g.has_outline)}),{encoded:0,reviewed:0,outlined:0}),[state.glyphs]);
 const metadata=state.properties.metadata;
 return <section className="workflow-finish" aria-label={t.export}>
  <div className="workflow-finish-content">
   <h1>{t.export}</h1><h2>{state.family}</h2>
   <div className="workflow-overview">
    <section aria-label={m.info}><h3>{m.info}</h3><dl>{([[m.style,metadata.style],[m.copyright,metadata.copyright],[m.license,metadata.license],[m.url,metadata.license_url]] as const).map(([key,value])=><div key={key}><dt>{key}</dt><dd>{value||'—'}</dd></div>)}</dl></section>
    <section aria-label={l.check}><h3>{l.check}</h3><dl><div><dt>{l.characters}</dt><dd>{stats.encoded.toLocaleString()}</dd></div><div><dt>{l.reviewed}</dt><dd>{stats.reviewed.toLocaleString()} / {state.glyphs.length.toLocaleString()}</dd></div><div><dt>{l.outlined}</dt><dd>{stats.outlined.toLocaleString()}</dd></div></dl></section>
   </div>
   {!state.source_font&&<GlyphIssues key={preflightRequest?.sequence??0} request={preflightRequest} state={state} onGlyph={onGlyph} locked={navigationLocked}/>}
   <div className="workflow-finish-actions"><button onClick={onProperties}><Icon name="info"/>{m.info}</button><button className="primary" onClick={onExport}><Icon name="download"/>{libraryMessages[state.workspace.locale].exportFont}</button></div>
  </div>
 </section>;
}
