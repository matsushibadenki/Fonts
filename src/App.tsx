import {collectGlyphIssues,filterGlyphIssues,preflightLabels,preflightPageSize,type PreflightPosition,type PreflightRequest} from './preflight';
import {invoke} from '@tauri-apps/api/core';
import {FinishPage,SpacingPage,workflowLabels} from './WorkflowPages';
import {pathError} from './path-i18n';
import {FontImport,fontImportError} from './FontImport';
import {DocumentTabs,documentError} from './DocumentTabs';
import {DockTree} from './DockTree';
import {referenceCommand} from './ReferenceImages';
import {referenceError} from './reference-i18n';
import {Preferences} from './Preferences';
import {FontProperties} from './FontProperties';
import {fontEditMessages} from './font-edit-i18n';
import {proofCommand,proofError} from './ProofControls';
import {Recovery} from './Recovery';
import {FontExport} from './FontExport';
import {libraryMessages} from './library-i18n';
import {glyphLabel,unicodeCode} from './unicode';
import {lazy,Suspense,useEffect,useMemo,useRef,useState} from 'react';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {isTauri} from '@tauri-apps/api/core';
import {useWorkspace} from './bridge';
import {messages} from './i18n';
import type {Key} from './i18n';
import {Canvas} from './Canvas';
import {IconButton,Panel} from './Panel';
import {Icon} from './icons';
import type {Dock,Layout,Panel as PanelId,Snapshot,SplitSide} from './types';
const FontLibrary=lazy(()=>import('./FontLibrary').then(module=>({default:module.FontLibrary})));
const panelIds:PanelId[]=['glyphs','metrics','outline','snippets'];
function DropZone({dock,t,onDrop}:{dock:Dock;t:(k:Key)=>string;onDrop:(p:PanelId,d:Dock)=>void}){
  const [over,setOver]=useState(false);
  return <div className={`drop-zone drop-${dock} ${over?'over':''}`} data-dock={dock} onDragOver={e=>{e.preventDefault();e.dataTransfer.dropEffect='move';setOver(true);}} onDragLeave={()=>setOver(false)} onDrop={e=>{e.preventDefault();setOver(false);const p=e.dataTransfer.getData('text/plain') as PanelId;if(panelIds.includes(p))onDrop(p,dock);}}><Icon name={dock}/><span>{t(dock)}</span></div>;
}
export default function App(){
  const label=isTauri()?getCurrentWindow().label:'main';
  return label==='font-library'
    ? <Suspense fallback={null}><FontLibrary/></Suspense>
    : <EditorApp label={label}/>;
}
function EditorApp({label}:{label:string}){

  const {state,error,setError,edit,layout,run,refresh}=useWorkspace();
  const [stage,setStage]=useState<'space'|'export'|null>(null);
  const [preflightRequest,setPreflightRequest]=useState<(PreflightRequest & {epoch:number})|null>(null);
  const [issueEdit,setIssueEdit]=useState<(PreflightPosition & {epoch:number;glyph:number})|null>(null);
  const [navigating,setNavigating]=useState(false);
  const exportButton=useRef<HTMLButtonElement>(null);
  const propertiesButton=useRef<HTMLButtonElement>(null);
  const [overlayOpen,setOverlayOpen]=useState(false);
  const [dragging,setDragging]=useState<PanelId|null>(null);
  const dragRef=useRef<PanelId|null>(null);
  const setDrag=(p:PanelId|null)=>{dragRef.current=p;setDragging(p);};
  const floating=panelIds.find(p=>label===`panel-${p}`);
  const t=(key:Key)=>messages[state?.workspace.locale||'ja'][key];
  useEffect(()=>{document.documentElement.lang=state?.workspace.locale==='zh_cn'?'zh-CN':state?.workspace.locale||'ja';},[state?.workspace.locale]);
  useEffect(()=>{
    if(!state)return;
    const key=(e:KeyboardEvent)=>{
      if(e.target instanceof HTMLInputElement||e.target instanceof HTMLTextAreaElement||e.target instanceof HTMLSelectElement||(e.target instanceof HTMLElement&&e.target.isContentEditable)||e.isComposing)return;
      if((e.key==='Delete'||e.key==='Backspace')&&state.tool==='images'&&state.image_selected!==null&&!state.proof.active){e.preventDefault();void referenceCommand(state,{type:'remove',id:state.image_selected}).catch(e=>setError(referenceError(state.workspace.locale,e)));}
      if(e.key==='Escape'){setDrag(null);void edit({type:'cancel'});}
    };window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);
  },[state,edit,run]);
  const move=async(p:PanelId,d:Dock)=>{await layout({type:'dock',panel:p,dock:d});setDrag(null);};
  const actLayout=async(a:Layout)=>{await layout(a);setDrag(null);};
  const editingIssue=issueEdit?.epoch===state?.epoch&&issueEdit?.glyph===state?.glyph?issueEdit:null;
  const issueGlyphs=state?.glyphs;
  const issueFilter=editingIssue?.filter;
  const issueProgress=useMemo(()=>{
    if(!issueGlyphs||!issueFilter||!editingIssue)return null;
    const rows=filterGlyphIssues(collectGlyphIssues(issueGlyphs)[issueFilter],editingIssue.query);
    const firstAtOrAfter=rows.findIndex(glyph=>glyph.id>=editingIssue.glyph);
    const index=firstAtOrAfter<0?rows.length:firstAtOrAfter;
    const pending=rows[index]?.id===editingIssue.glyph;
    const target=(index:number)=>rows[index]
      ?{id:rows[index].id,filter:issueFilter,query:editingIssue.query,index,page:Math.floor(index/preflightPageSize)}
      :null;
    return {remaining:rows.length,pending,previous:target(index-1),next:target(index+Number(pending))};
  },[issueGlyphs,issueFilter,editingIssue]);
  const nextIssue=issueProgress?.next;
  const previousIssue=issueProgress?.previous;
  if(!state)return <div className="startup"><span className="brand-mark">F</span><p>{error==='native_required'?t('startup'):error||t('loading')}</p>{error!=='native_required'&&<button onClick={()=>void refresh()}>{t('retry')}</button>}</div>;
  const page=stage==='space'&&(state.source_font||state.components.editing)?null:stage;
  const active=page??(state.proof.active?'test':'draw');
  const navigate=async(k:'draw'|'space'|'test'|'export')=>{
    if(k==='space'||k==='export'){setStage(k);setError('');return;}
    if(k==='draw'&&state.source_font){setStage(null);return;}
    setNavigating(true);
    try{await proofCommand(state,k==='test'?{type:'prepare',settings:state.proof.settings}:{type:'close'});setStage(null);setError('');}
    catch(e){setError(proofError(state,String(e)));}
    finally{setNavigating(false);}
  };
  const goToChecklist=(position:PreflightPosition)=>{
    setIssueEdit(null);
    setPreflightRequest(previous=>({...position,epoch:state.epoch,sequence:(previous?.sequence??0)+1}));
    setStage('export');
    setError('');
  };
  const navigationLocked=navigating||!!state.components.editing||state.pen_points>0||state.image_editing||!!state.snippets.placement;
  const canCloseContour=(index:number)=>{
    const contour=state.contours[index];
    return contour&&!contour.closed&&!contour.linked&&contour.segments.length>0;
  };
  const selectedContour=state.selection?.contour??-1;
  const openContour=editingIssue?.filter==='open'
    ?(canCloseContour(selectedContour)?selectedContour:state.contours.findIndex((_,index)=>canCloseContour(index)))
    :-1;
  const closeIssueContour=async()=>{
    if(navigationLocked||openContour<0)return;
    setNavigating(true);
    try{
      await invoke('edit',{epoch:state.epoch,action:{type:'path_operation',id:state.glyph,
        contour:openContour,segment:0,operation:'toggle_closed',revision:state.revision}});
      setError('');
    }catch(error){
      setError(String(error));
    }finally{
      await refresh();
      setNavigating(false);
    }
  };
  const openIssueGlyph=async(id:number|null,position:PreflightPosition,markReviewed=false)=>{
    if(navigationLocked)return;
    setNavigating(true);
    try {
      if(state.proof.active)await proofCommand(state,{type:'close'});
      if(markReviewed){
        await invoke('edit',{epoch:state.epoch,action:{type:'review',id:state.glyph,revision:state.revision}});
      }
      if(id===null){
        goToChecklist(position);
        return;
      }
      await invoke('edit',{epoch:state.epoch,action:{type:'select_glyph',id}});
      setIssueEdit({...position,epoch:state.epoch,glyph:id});
      setStage(null);
      setError('');
    } catch(error) {
      setError(String(error));
    } finally {
      await refresh();
      setNavigating(false);
    }
  };
  return <div className={`app ${floating?'floating-app':''}`} onPointerUp={e=>{
    if(!dragRef.current)return;
    const relative=document.elementFromPoint(e.clientX,e.clientY)?.closest<HTMLElement>('[data-relative]');
    if(relative){const panel=dragRef.current;setDrag(null);void actLayout({type:'relative',panel,target:relative.dataset.target as PanelId,side:relative.dataset.relative as SplitSide});return;}
    const hit=document.elementFromPoint(e.clientX,e.clientY)?.closest<HTMLElement>('[data-dock]');
    const dock=hit?.dataset.dock as Dock|undefined;
    const panel=dragRef.current;setDrag(null);
    if(dock)void actLayout({type:'dock',panel,dock});else void actLayout({type:'float',panel});
  }}>
    {floating?<Panel id={floating} state={state} t={t} edit={edit} layout={actLayout} floating/>:<>
      <header className="app-header">
        <span className="brand"><img className="brand-icon" src="/app-icon.svg" alt=""/>Fonts<span className="slash">/</span></span><span className="family">{state.family}{state.dirty&&<span className="dirty-dot" title={t('draft')}>●</span>}</span>
        <nav className="workflow" aria-label={workflowLabels[state.workspace.locale].workflow}>{(['draw','space','test','export'] as const).map(k=><button key={k} className={active===k?'active':''} aria-current={active===k?'page':undefined} disabled={navigating||((k==='test'||k==='space')&&(!!state.source_font||!!state.components.editing))} title={t(k)} onClick={()=>void navigate(k)}>{t(k)}</button>)}</nav>
        <div className="app-actions">
          <IconButton icon="undo" label={t('undo')} disabled={!state.can_undo} onClick={()=>void edit({type:'undo',revision:state.revision})}/>
          <IconButton icon="redo" label={t('redo')} disabled={!state.can_redo} onClick={()=>void edit({type:'redo',revision:state.revision})}/>
          <span className="action-divider" aria-hidden="true"/>
          <IconButton icon="newDocument" label={t('newDocument')} onClick={()=>void run('new_project')}/>
          <IconButton icon="folder" label={t('openFile')} onClick={()=>void run('open_project')}/>
          <FontImport state={state} onError={setError} onOpenChange={setOverlayOpen}/>
          <span className="action-divider" aria-hidden="true"/>
          <IconButton icon="save" label={t('save')} onClick={()=>void run('save_project')}/>
          <FontExport onInspect={filter=>goToChecklist({filter,page:0,query:''})} buttonRef={exportButton} state={state} onOpenChange={setOverlayOpen}/>
          <Recovery locale={state.workspace.locale} onOpenChange={setOverlayOpen}/>
          <span className="action-divider" aria-hidden="true"/>
          <IconButton icon="library" label={libraryMessages[state.workspace.locale].library} onClick={()=>void run('open_font_library')}/>
          <FontProperties buttonRef={propertiesButton} state={state} onOpenChange={setOverlayOpen}/>
          <span className="action-divider" aria-hidden="true"/>
          <Preferences state={state} onOpenChange={setOverlayOpen}/>
        </div>
      </header>
      <DocumentTabs state={state} onError={setError} onNew={()=>void run('new_project')}/>
      <main className={`workspace workflow-workspace ${page==='space'?'workflow-space-layout':''}`}>
        {!page&&<DockArea dock="left" state={state} t={t} edit={edit} layout={actLayout} onDrag={setDrag} onDrop={move} dragging={dragging}/>}
        <div className={`center-column ${page==='export'?'workflow-hidden':''}`} inert={page==='export'}>{!page&&!state.proof.active&&editingIssue&&<div className="issue-edit-bar">
          <button type="button" disabled={navigationLocked} onClick={()=>goToChecklist(editingIssue)}>‹ {preflightLabels[state.workspace.locale].back}</button>
          <button type="button" disabled={navigationLocked||!previousIssue} onClick={()=>{if(previousIssue)void openIssueGlyph(previousIssue.id,previousIssue);}}>‹ {preflightLabels[state.workspace.locale].previousIssue}</button>
          <button type="button" disabled={navigationLocked||!nextIssue} onClick={()=>{if(nextIssue)void openIssueGlyph(nextIssue.id,{filter:nextIssue.filter,page:nextIssue.page,query:nextIssue.query});}}>{preflightLabels[state.workspace.locale].advance} ›</button>
          {openContour>=0&&<button type="button" disabled={navigationLocked} onClick={()=>void closeIssueContour()}>
            <Icon name="closePath"/>{preflightLabels[state.workspace.locale].closeContour} #{openContour+1}
          </button>}
          {editingIssue.filter==='review'&&!state.reviewed&&<button type="button" disabled={navigationLocked} onClick={()=>{
            const page=nextIssue?Math.floor(Math.max(0,nextIssue.index-1)/preflightPageSize):editingIssue.page;
            void openIssueGlyph(nextIssue?.id??null,{filter:'review',page,query:editingIssue.query},true);
          }}><Icon name="check"/>{preflightLabels[state.workspace.locale][nextIssue?'reviewNext':'reviewBack']}</button>}
          {issueProgress?.remaining===0&&<button type="button" className="issue-export-button"
            disabled={navigationLocked||overlayOpen} onClick={()=>exportButton.current?.click()}>
            <Icon name="download"/>{preflightLabels[state.workspace.locale].exportSettings}
          </button>}
          {issueProgress&&<small role="status">
            {preflightLabels[state.workspace.locale][editingIssue.filter]} · {preflightLabels[state.workspace.locale].remaining(issueProgress.remaining)}
            {!issueProgress.pending&&` · ${preflightLabels[state.workspace.locale].resolved}`}
          </small>}
        </div>}<Canvas spacing={page==='space'} state={state} t={t} edit={edit} dragging={!!dragging||overlayOpen||page==='export'} onError={setError}/>
          {!page&&<DockArea dock="bottom" state={state} t={t} edit={edit} layout={actLayout} onDrag={setDrag} onDrop={move} dragging={dragging}/>}
        </div>
        {!page&&<DockArea dock="right" state={state} t={t} edit={edit} layout={actLayout} onDrag={setDrag} onDrop={move} dragging={dragging}/>}
        {page==='space'&&<SpacingPage key={state.epoch} state={state} edit={edit} onError={setError}/>}
        {page==='export'&&<FinishPage preflightRequest={preflightRequest?.epoch===state.epoch?preflightRequest:null} key={state.epoch} state={state} onGlyph={(id,position)=>void openIssueGlyph(id,position)} navigationLocked={navigationLocked} onProperties={()=>propertiesButton.current?.click()} onExport={()=>exportButton.current?.click()}/>}
        {!!dragging&&<div className="drop-overlay">{(['left','right','bottom'] as const).map(d=><DropZone dock={d} key={d} t={t} onDrop={(p,d)=>void move(p,d)}/>)}</div>}
      </main>
      <footer className="statusbar"><span>{state.codepoints.length?glyphLabel(state.character):state.name} · {state.codepoints.map(unicodeCode).join(', ')}</span><span>{t('baseline')} 0 <b>·</b> {t('ascender')} {state.ascender} <b>·</b> {t('descender')} {state.descender}</span><span>{state.contours.length} {t('contours')} <b>·</b> {t(state.reviewed?'reviewed':'draft')}</span></footer>
    </>}
    {error&&<div role="alert" className="error-toast"><Icon name="info"/><span title={error}>{t('error')}: {error==='UnicodeConflict'?fontEditMessages[state.workspace.locale].conflict:error==='InvalidUnicode'?t('invalidUnicode'):error==='TooLarge'?t('unicodeLimit'):pathError(state.workspace.locale,error)??documentError(state.workspace.locale,error)??fontImportError(state.workspace.locale,referenceError(state.workspace.locale,error))}</span><button aria-label={t('cancel')} onClick={()=>setError('')}><Icon name="close"/></button></div>}
  </div>;
}
function DockArea({dock,state,t,edit,layout,onDrag,onDrop,dragging}:{dragging:PanelId|null;dock:Dock;state:Snapshot;t:(k:Key)=>string;edit:(a:{type:string;[k:string]:unknown})=>Promise<void>;layout:(a:Layout)=>Promise<void>;onDrag:(p:PanelId|null)=>void;onDrop:(p:PanelId,d:Dock)=>Promise<void>}){
  const resize=useRef<{x:number;y:number;size:number;value:number}|null>(null);
  const [preview,setPreview]=useState<number|null>(null);
  const panels=panelIds.filter(p=>{const v=state.workspace.panels[p];return v.kind==='docked'&&v.dock===dock;});
  if(!panels.length)return null;
  const tree=state.workspace.trees[dock];
  return <aside data-dock={dock} className={`dock dock-${dock}`} style={dock==='bottom'?{height:preview??state.workspace.bottom_height}:{width:preview??(dock==='left'?state.workspace.left_width:state.workspace.right_width)}} onDragOver={e=>e.preventDefault()} onDrop={e=>{e.preventDefault();const p=e.dataTransfer.getData('text/plain') as PanelId;if(panelIds.includes(p))void onDrop(p,dock);}}>
    <div className={`dock-resizer resizer-${dock}`} role="separator" aria-label={t(dock)} aria-orientation={dock==='bottom'?'horizontal':'vertical'} tabIndex={0}
      onPointerDown={e=>{e.preventDefault();e.stopPropagation();e.currentTarget.focus();const r=e.currentTarget.parentElement!.getBoundingClientRect();const size=dock==='bottom'?r.height:r.width;resize.current={x:e.clientX,y:e.clientY,size,value:size};e.currentTarget.setPointerCapture(e.pointerId);}}
      onPointerMove={e=>{const r=resize.current;if(!r)return;const delta=dock==='left'?e.clientX-r.x:dock==='right'?r.x-e.clientX:r.y-e.clientY;const min=dock==='left'?160:dock==='right'?180:100;const max=dock==='bottom'?520:360;const value=Math.max(min,Math.min(max,r.size+delta));r.value=value;setPreview(value);}}
      onPointerUp={e=>{e.stopPropagation();if(!resize.current)return;const value=resize.current.value;resize.current=null;setPreview(null);void layout({type:'resize',dock,value});}}
      onPointerCancel={()=>{resize.current=null;setPreview(null);}}
      onKeyDown={e=>{if(!['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(e.key))return;e.preventDefault();const size=dock==='bottom'?state.workspace.bottom_height:dock==='left'?state.workspace.left_width:state.workspace.right_width;const delta=e.key==='ArrowRight'||e.key==='ArrowDown'?10:-10;const min=dock==='left'?160:dock==='right'?180:100;const max=dock==='bottom'?520:360;void layout({type:'resize',dock,value:Math.max(min,Math.min(max,size+delta))});}}/>
    {tree&&<DockTree node={tree} dock={dock} path={[]} state={state} t={t} edit={edit} layout={layout} onDrag={onDrag} dragging={dragging}/>}
  </aside>;
}
