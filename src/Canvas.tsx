import {SourceFontEditor,sourceFontHelp} from './SourceFontEditor';
import {componentCommand,componentError,componentLabels} from './component-i18n';
import {pathLabels,pathError,processingLabels} from './path-i18n';
import {snippetCommand,snippetLabels} from './snippet-i18n';
import {placeReference} from './ReferenceImages';
import {referenceLabels,referenceError} from './reference-i18n';
import {ProofControls,proofCommand,proofLabels,proofError} from './ProofControls';
import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {IconButton} from './Panel';
import {Icon} from './icons';
import type {Edit,Snapshot} from './types';
import type {Key} from './i18n';
export function Canvas({state,t,edit,dragging,onError,spacing=false}:{state:Snapshot;t:(k:Key)=>string;edit:(a:Edit)=>Promise<void>;dragging:boolean;spacing?:boolean;onError:(s:string)=>void}){
  const ref=useRef<HTMLDivElement>(null);
  const [gpu,setGpu]=useState('');
  const [importing,setImporting]=useState(false);
  const pathText=pathLabels[state.workspace.locale];
  const imageText=referenceLabels[state.workspace.locale];
  const pointerContext=useRef<{epoch:number;revision:number;glyph:number;token:string;spacing:boolean}|null>(null);
  const queue=useRef(Promise.resolve());
  const latest=useRef<{x:number;y:number;shift:boolean;alt:boolean}|null>(null);
  const frame=useRef(0);
  const captured=useRef(false);
  const panGesture=useRef(false);
  const [spaceHeld,setSpaceHeld]=useState(false);
  const [panning,setPanning]=useState(false);
  const canPan=!dragging&&!state.proof.active&&!state.image_editing&&!state.snippets.placement;
  const toolsHelp={
    en:'V Select · P Pen · H Hand · Space + drag or middle drag to pan',
    ja:'V 選択・P ペン・H 手のひら・スペース＋ドラッグまたは中ボタンで移動',
    zh_cn:'V 选择 · P 钢笔 · H 抓手 · 按住空格拖动或用中键平移',
  }[state.workspace.locale];
  const previous=useRef({x:0,y:0});
  const stateRef=useRef(state);stateRef.current=state;
  const errorRef=useRef(onError);errorRef.current=onError;
  const send=(phase:string,x:number,y:number,shift=false,alt=false)=>{
    const s=stateRef.current;
    const context=pointerContext.current??{epoch:s.epoch,revision:s.revision,glyph:s.glyph,token:crypto.randomUUID(),spacing:false};
    queue.current=queue.current.then(()=>invoke<void>('pointer',{request:{phase,x,y,shift,alt,...context}})).catch(e=>errorRef.current(pathError(s.workspace.locale,String(e))??referenceError(s.workspace.locale,e)));
  };
  const cancel=()=>{
    setSpaceHeld(false);
    setPanning(false);
    if(!captured.current)return;
    captured.current=false;
    cancelAnimationFrame(frame.current);
    frame.current=0;
    latest.current=null;
    if(!panGesture.current)send('cancel',0,0);
    panGesture.current=false;
    pointerContext.current=null;
  };
  useEffect(()=>{
    const releaseSpace=(event:KeyboardEvent)=>{if(event.code==='Space')setSpaceHeld(false);};
    window.addEventListener('keyup',releaseSpace);
    window.addEventListener('blur',cancel);
    return()=>{
      window.removeEventListener('keyup',releaseSpace);
      window.removeEventListener('blur',cancel);
      cancel();
    };
  },[]);
  useEffect(()=>{cancel();},[dragging,spacing,state.epoch,state.glyph,state.proof.active]);
  const panTo=(point:{x:number;y:number})=>{
    const dx=point.x-previous.current.x;
    const dy=point.y-previous.current.y;
    previous.current=point;
    if(dx||dy){
      const epoch=stateRef.current.epoch;
      queue.current=queue.current.then(async()=>{
        if(stateRef.current.epoch===epoch)await edit({type:'pan',dx,dy});
      });
    }
  };
  useEffect(()=>{
    const el=ref.current;if(!el)return;
    let disposed=false;let running=false;let pending=false;
    const sync=async()=>{
      if(disposed)return;if(running){pending=true;return;}running=true;
      const r=el.getBoundingClientRect();
      try{const info=await invoke<string>('canvas',{request:{x:r.x,y:r.y,width:r.width,height:r.height,visible:!dragging,spacing}});if(!disposed&&info!=='hidden')setGpu(info);}
      catch(e){if(!disposed){setGpu('');errorRef.current(String(e));}}
      finally{running=false;if(pending){pending=false;void sync();}}
    };
    const observer=new ResizeObserver(()=>void sync());observer.observe(el);
    window.addEventListener('resize',sync);void sync();
    return()=>{disposed=true;observer.disconnect();window.removeEventListener('resize',sync);};
  },[dragging,spacing,state.workspace.revision]);
  useEffect(()=>{if(state.proof.active&&!state.proof.color&&!state.source_font)void proofCommand(state,{type:'prepare',settings:state.proof.settings}).catch(e=>{if(String(e)!=='Conflict')onError(proofError(state,String(e)));});},[state.epoch,state.revision]);
  useEffect(()=>()=>cancelAnimationFrame(frame.current),[]);
  return <section className="editor-center">
    {state.components.editing&&<div className="component-edit-bar"><Icon name="snippets"/><small>{componentLabels[state.workspace.locale].editing}</small><strong title={state.components.editing.name}>{state.components.editing.name}</strong><span className="panel-help" tabIndex={0} role="img" title={componentLabels[state.workspace.locale].editingHelp} aria-label={componentLabels[state.workspace.locale].editingHelp}><Icon name="info"/></span><IconButton icon="check" label={componentLabels[state.workspace.locale].exitEdit} disabled={state.image_editing||!!state.snippets.placement||state.pen_points>0} onClick={()=>void componentCommand(state,{type:'exit_edit'}).catch(e=>onError(componentError(state.workspace.locale,e)))}/></div>}
    {state.source_font?<SourceFontEditor state={state} onError={onError}/>:state.proof.active?(state.proof.color?<div className="canvas-tools"><span className="color-preview-label">{state.proof.source}</span><span className="tool-spacer"/><IconButton icon="close" label={state.workspace.locale==='ja'?'プレビューを閉じる':state.workspace.locale==='zh_cn'?'关闭预览':'Close preview'} onClick={()=>void proofCommand(state,{type:'close'})}/></div>:<ProofControls state={state} onError={onError}/>):<div className="canvas-tools drawing-toolbar">
      {!spacing&&<><div className="drawing-tool-group">
      {(['nodes','pen','pan'] as const).map(tool=><IconButton key={tool} icon={tool} label={`${t(tool)} (${{nodes:'V',pen:'P',pan:'H'}[tool]})`} active={state.tool===tool} onClick={()=>void edit({type:'tool',tool})}/>)}
      </div>
      {state.tool==='pen'&&<div className="drawing-tool-group">
        <IconButton icon="closePath" label={pathText.close} disabled={state.pen_points<(state.pen_continuing?2:3)} onClick={()=>void queue.current.then(()=>edit({type:'finish_pen'}))}/>
        <IconButton icon="check" label={pathText.open} disabled={state.pen_points<2} onClick={()=>void queue.current.then(()=>edit({type:'finish_open_pen'}))}/>
        <IconButton icon="undo" label={pathText.back} disabled={!state.pen_points} onClick={()=>void queue.current.then(()=>edit({type:'back_pen'}))}/>
      </div>}
      </>}
      <div className="drawing-tool-group">
      <IconButton icon="fill" label={t('fill')} active={state.fill} onClick={()=>void edit({type:'fill'})}/>
      <IconButton icon="nodes" label={t('showNodes')} active={state.nodes} onClick={()=>void edit({type:'nodes'})}/>
      </div>
      {!spacing&&<div className="drawing-tool-group">
      <IconButton icon="imageAdd" label={imageText.place} disabled={!!state.components.editing||importing||state.image_editing} onClick={()=>{setImporting(true);void placeReference(state).catch(e=>onError(referenceError(state.workspace.locale,e))).finally(()=>setImporting(false));}}/>
      <IconButton icon="images" label={imageText.select} disabled={!!state.components.editing} active={state.tool==='images'} onClick={()=>void edit({type:'tool',tool:'images'})}/>
      <IconButton icon="snippets" label={snippetLabels[state.workspace.locale].title} active={!!state.snippets.placement} onClick={()=>void snippetCommand(state,{type:'open'}).catch(e=>onError(String(e)))}/>
      </div>}
      <div className="drawing-tool-group drawing-view-group">
      <IconButton icon="minus" label="−" onClick={()=>void edit({type:'zoom',value:Math.max(.2,state.zoom/1.2)})}/>
      <button className="zoom" onClick={()=>void edit({type:'reset_view'})} title={t('fit')}>{Math.round(state.zoom*100)}%</button>
      <IconButton icon="plus" label="+" onClick={()=>void edit({type:'zoom',value:Math.min(8,state.zoom*1.2)})}/>
      <IconButton icon="fit" label={t('fit')} onClick={()=>void edit({type:'reset_view'})}/>
      {!spacing&&<span className="panel-help" role="img" tabIndex={0} title={toolsHelp} aria-label={toolsHelp}><Icon name="info"/></span>}
      </div>
    </div>}
    {state.snippets.placement&&<div className="snippet-confirm"><Icon name="snippets"/><span>{state.snippets.reference?componentLabels[state.workspace.locale].preview:snippetLabels[state.workspace.locale].preview}</span><IconButton icon="check" label={snippetLabels[state.workspace.locale].commit} onClick={()=>void snippetCommand(state,{type:'commit'}).catch(e=>onError(String(e)))}/><IconButton icon="close" label={snippetLabels[state.workspace.locale].cancel} onClick={()=>void snippetCommand(state,{type:'cancel'}).catch(e=>onError(String(e)))}/></div>}
    <div className={`native-canvas tool-${state.tool}${panning?' canvas-panning':spaceHeld&&canPan?' canvas-pan-ready':''}`} ref={ref} role="application" aria-label={t('native')} tabIndex={0}
      onPointerDown={event=>{
        if(captured.current||dragging)return;
        const pan=canPan&&(event.button===1||(event.button===0&&(spaceHeld||(!spacing&&state.tool==='pan'))));
        if(!pan&&event.button!==0)return;
        const rect=event.currentTarget.getBoundingClientRect();
        const point={x:event.clientX-rect.x,y:event.clientY-rect.y};
        if(state.proof.active){send('down',point.x,point.y);return;}
        event.preventDefault();
        event.currentTarget.focus();
        event.currentTarget.setPointerCapture(event.pointerId);
        captured.current=true;
        panGesture.current=pan;
        previous.current=point;
        if(pan){setPanning(true);return;}
        pointerContext.current={epoch:state.epoch,revision:state.revision,glyph:state.glyph,token:crypto.randomUUID(),spacing};
        send('down',point.x,point.y,event.shiftKey,event.altKey);
      }}
      onPointerMove={event=>{
        if(!captured.current||!event.currentTarget.hasPointerCapture(event.pointerId))return;
        const rect=event.currentTarget.getBoundingClientRect();
        latest.current={x:event.clientX-rect.x,y:event.clientY-rect.y,shift:event.shiftKey,alt:event.altKey};
        if(frame.current)return;
        frame.current=requestAnimationFrame(()=>{
          frame.current=0;
          const point=latest.current;
          latest.current=null;
          if(!point)return;
          if(panGesture.current)panTo(point);
          else send('move',point.x,point.y,point.shift,point.alt);
        });
      }}
      onPointerUp={event=>{
        if(!captured.current||!event.currentTarget.hasPointerCapture(event.pointerId))return;
        captured.current=false;
        cancelAnimationFrame(frame.current);
        frame.current=0;
        latest.current=null;
        const rect=event.currentTarget.getBoundingClientRect();
        const point={x:event.clientX-rect.x,y:event.clientY-rect.y};
        if(panGesture.current){
          panTo(point);
          panGesture.current=false;
          setPanning(false);
          return;
        }
        send('move',point.x,point.y,event.shiftKey,event.altKey);
        send('up',point.x,point.y,event.shiftKey,event.altKey);
        pointerContext.current=null;
      }}
      onPaste={e=>{e.preventDefault();void invoke('paste_paths',{epoch:state.epoch,revision:state.revision,glyph:state.glyph}).catch(e=>onError(referenceError(state.workspace.locale,e)));}}
      onPointerCancel={cancel} onLostPointerCapture={()=>{if(captured.current)cancel();}}
      onKeyDown={e=>{if(e.nativeEvent.isComposing)return;
        if(canPan&&e.code==='Space'&&!e.metaKey&&!e.ctrlKey&&!e.altKey){
          e.preventDefault();
          setSpaceHeld(true);
          return;
        }
        if(!spacing&&canPan&&!state.source_font&&!captured.current&&!state.pen_points&&!e.metaKey&&!e.ctrlKey&&!e.altKey&&!e.shiftKey){
          const shortcuts={v:'nodes',p:'pen',h:'pan'} as const;
          const tool=shortcuts[e.key.toLowerCase() as keyof typeof shortcuts];
          if(tool){
            e.preventDefault();
            if(tool!==state.tool)void queue.current.then(()=>edit({type:'tool',tool}));
            return;
          }
        }
        if(spacing&&e.key!=='Escape')return;
        if(state.tool==='nodes'&&!state.proof.active){if((e.metaKey||e.ctrlKey)&&e.key.toLowerCase()==='a'){e.preventDefault();e.stopPropagation();void queue.current.then(()=>edit({type:e.shiftKey?'select_all_controls':'select_all_nodes'}));return;}const delta:Record<string,[number,number]>={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,1],ArrowDown:[0,-1]};if(delta[e.key]&&(state.selected_nodes.length+(state.selected_controls?.length??0))){e.preventDefault();e.stopPropagation();const [dx,dy]=delta[e.key];void queue.current.then(()=>edit({type:'move_selected',dx:dx*(e.shiftKey?10:1),dy:dy*(e.shiftKey?10:1),revision:state.revision}));return;}}if(e.key==='Enter'&&state.tool==='pen'){e.preventDefault();void queue.current.then(()=>edit({type:e.shiftKey?'finish_open_pen':'finish_pen'}));}if((e.key==='Backspace'||e.key==='Delete')&&state.tool==='pen'){e.preventDefault();void queue.current.then(()=>edit({type:'back_pen'}));}if(e.key==='Escape'){e.preventDefault();e.stopPropagation();cancel();void queue.current.then(()=>edit({type:'cancel'}));}}}

    >{!gpu&&<span className="canvas-starting">{t('native')}</span>}</div>
    {state.proof.active&&!state.proof.color&&<input className="proof-scroll" aria-label={proofLabels[state.workspace.locale].scroll} type="range" min={0} max={Math.max(0,state.proof.height-(ref.current?.clientHeight||0))} step={20} value={state.proof.settings.scroll} onChange={e=>void proofCommand(state,{type:'scroll',value:Number(e.target.value)}).catch(e=>onError(String(e)))}/>}
    <div className="canvas-caption"><span className="canvas-info" tabIndex={0} role="img" aria-label={state.source_font?sourceFontHelp(state):state.tool==='snippets'?snippetLabels[state.workspace.locale].help:state.tool==='images'?imageText.help:(state.tool==='pen'?pathText.help:processingLabels[state.workspace.locale].help)} title={state.source_font?sourceFontHelp(state):state.tool==='snippets'?snippetLabels[state.workspace.locale].help:state.tool==='images'?imageText.help:(state.tool==='pen'?pathText.help:processingLabels[state.workspace.locale].help)}><Icon name="info"/></span><span title={gpu}>{gpu?t('ready'):t('gpuError')}</span></div>
  </section>;
}
