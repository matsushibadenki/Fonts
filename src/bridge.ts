import {manageSubscriptions} from './event-subscriptions';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {useCallback,useEffect,useRef,useState} from 'react';
import type {Edit,Layout,Snapshot} from './types';
export function useWorkspace(){
  const [state,setState]=useState<Snapshot|null>(null);
  const [error,setError]=useState('');
  const generation=useRef(0);
  const current=useRef<Snapshot|null>(null);
  const refresh=useCallback(async()=>{
    const n=++generation.current;
    const baseline=current.current;
    try{
      const result=await invoke<Omit<Snapshot,'glyphs'> & {glyphs?:Snapshot['glyphs']}>('snapshot',{
        knownGlyphsToken:baseline?.glyphs_token??null,
      });
      if(n!==generation.current)return;
      const glyphs=result.glyphs??baseline?.glyphs;
      if(!glyphs)throw new Error('missing_glyphs_snapshot');
      const snapshot={...result,glyphs};
      current.current=snapshot;
      setState(snapshot);
    }catch(e){if(n===generation.current)setError(String(e));}
  },[]);
  useEffect(()=>{
    if(!isTauri()){setError('native_required');return;}
    const unsubscribe=manageSubscriptions([listen('state-changed',()=>void refresh()),listen<string>('canvas-error',e=>setError(e.payload)),listen<string>('menu-edit',e=>{
      const target=document.activeElement;
      if(target instanceof HTMLInputElement||target instanceof HTMLTextAreaElement||(target instanceof HTMLElement&&target.isContentEditable)){
        if(e.payload==='paste'){void invoke('paste_text').catch(e=>setError(String(e)));}else{document.execCommand(e.payload==='redo'?'redo':'undo');}return;
      }
      const s=current.current;if(e.payload==='paste'){if(s)void invoke('paste_paths',{epoch:s.epoch,revision:s.revision,glyph:s.glyph}).then(()=>setError('')).catch(e=>setError(String(e)));return;}if(!s||(e.payload==='undo'?!s.can_undo:!s.can_redo))return;
      void invoke('edit',{epoch:s.epoch,action:{type:e.payload,revision:s.revision}}).catch(e=>setError(String(e)));
    })],()=>void refresh(),e=>setError(String(e)));
    const focus=()=>{const el=document.activeElement;void invoke('text_focus',{focused:el instanceof HTMLInputElement||el instanceof HTMLTextAreaElement||(el instanceof HTMLElement&&el.isContentEditable)}).catch(()=>{});};
    const scheduleFocus=()=>queueMicrotask(focus);
    document.addEventListener('focusin',scheduleFocus);document.addEventListener('focusout',scheduleFocus);
    return()=>{document.removeEventListener('focusin',scheduleFocus);document.removeEventListener('focusout',scheduleFocus);unsubscribe();generation.current++;};
  },[refresh]);
  const run=useCallback(async(command:string,args?:Record<string,unknown>)=>{
    try{await invoke(command,args);setError('');}catch(e){setError(String(e));void refresh();}
  },[refresh]);
  const edit=useCallback((action:Edit)=>run('edit',{action,epoch:current.current?.epoch}),[run]);
  const layout=useCallback((action:Layout)=>run('layout',{action,revision:state?.workspace.revision}),[run,state?.workspace.revision]);
  return{state,error,setError,edit,layout,run,refresh};
}
