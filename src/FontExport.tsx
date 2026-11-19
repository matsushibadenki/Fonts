import {collectGlyphIssues,preflightFilters,preflightLabels,type PreflightFilter} from './preflight';
import {PostScriptFilename} from './PostScriptFilename';
import {hintingLabels,hintingError} from './hinting-i18n';
import {woff2Labels} from './woff2-i18n';
import {useEffect,useMemo,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {IconButton} from './Panel';
import {Icon} from './icons';
import {libraryMessages,libraryError} from './library-i18n';
import {messages} from './i18n';
import type {Snapshot} from './types';
export const fontOutputFormats=[['woff2','Web font (.woff2)'],['ttf','TrueType (.ttf)'],['otf','OpenType CFF (.otf)'],['cid_otf','OpenType CID-CFF (.otf)'],['pfa','Type 1 PFA (.pfa)'],['pfb','Type 1 PFB (.pfb)'],['cid','CID Type 1 (.cid)'],['cff','CFF (.cff)'],['cid_cff','CID-CFF (.cff)'],['cmap','Unicode → CID (.cmap)']];
const finderLabels={
  en:{reveal:'Show in Finder',missing:'The saved file is no longer at its original location.',failed:'Could not show the file in Finder.'},
  ja:{reveal:'Finderで表示',missing:'保存したファイルが元の場所にありません。',failed:'Finderでファイルを表示できませんでした。'},
  zh_cn:{reveal:'在访达中显示',missing:'已保存的文件不在原来的位置。',failed:'无法在访达中显示该文件。'},
};
export function FontExport({state,onOpenChange,buttonRef,onInspect}:{state:Snapshot;buttonRef?:React.Ref<HTMLButtonElement>;onOpenChange:(open:boolean)=>void;onInspect:(filter:PreflightFilter)=>void}){
  const dialog=useRef<HTMLDialogElement>(null);
  const pending=useRef(false);
  const inspectAfterClose=useRef<PreflightFilter|null>(null);
  const [open,setOpen]=useState(false);
  const [family,setFamily]=useState(state.family);
  const [postscriptName,setPostscriptName]=useState(false);
  const [format,setFormat]=useState('ttf');
  const [outline,setOutline]=useState('true_type');
  const [quality,setQuality]=useState(9);
  const [auto,setAuto]=useState(false);
  const [components,setComponents]=useState(false);
  const canComponents=!state.source_font&&(format==='ttf'||(format==='woff2'&&outline==='true_type'));
  const canAuto=!state.source_font&&['ttf','otf','cid_otf','cff','cid_cff','woff2'].includes(format);
  const autoCff=format!=='ttf'&&!(format==='woff2'&&outline==='true_type');
  const [report,setReport]=useState<{path:string;bytes:number;verified:boolean;reveal_in_finder:boolean}|null>(null);
  const w=woff2Labels[state.workspace.locale];
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState('');
  const checkOutlines=open&&!state.source_font&&format!=='cmap'&&!report;
  const issues=useMemo(()=>checkOutlines?collectGlyphIssues(state.glyphs):null,[checkOutlines,state.glyphs]);
  const issueKinds=issues?preflightFilters.filter(filter=>issues[filter].length>0):[];
  const preflight=preflightLabels[state.workspace.locale];
  const t=libraryMessages[state.workspace.locale];
  useEffect(()=>{setFamily(state.family);setError('');setReport(null);},[state.epoch,state.family]);
  useEffect(()=>{setFormat(state.source_font?.extension??'ttf');setAuto(false);},[state.epoch,state.source_font?.extension]);
  const save=async()=>{
    if(pending.current)return;
    pending.current=true;setBusy(true);setError('');setReport(null);
    try{const result=await invoke<{path:string;bytes:number;verified:boolean;reveal_in_finder:boolean}|null>('font_library_action',{operation:{type:'export',family,format,postscript_name:postscriptName,components:components&&canComponents,autohint:auto&&canAuto,woff2:{outline,quality}}});if(result)setReport(result);}
    catch(e){const message=String(e);const key=libraryError(message);setError(message==='woff2_invalid'?w.invalid:message==='woff2_options_invalid'?w.options:key?t[key]:(message.startsWith('autohint_')||message.startsWith('cff_hint_'))?hintingError(message,state.workspace.locale):`${t.failure}: ${message}`);}
    finally{pending.current=false;setBusy(false);}
  };
  const finder=finderLabels[state.workspace.locale];
  const reveal=async()=>{
    if(pending.current)return;
    pending.current=true;setBusy(true);setError('');
    try{await invoke('font_library_action',{operation:{type:'reveal_export'}});}
    catch(error){setError(String(error)==='font_output_missing'?finder.missing:finder.failed);}
    finally{pending.current=false;setBusy(false);}
  };
  return <>
    <IconButton buttonRef={buttonRef} icon="download" label={t.exportFont} onClick={()=>{setError('');setReport(null);dialog.current?.showModal();setOpen(true);onOpenChange(true);}}/>
    <dialog ref={dialog} className="font-export-dialog" onClose={()=>{
      setOpen(false);
      onOpenChange(false);
      const filter=inspectAfterClose.current;
      inspectAfterClose.current=null;
      if(filter)onInspect(filter);
    }} onCancel={e=>{if(pending.current)e.preventDefault();}} aria-labelledby="font-export-title">
      <form onSubmit={e=>{e.preventDefault();void save();}}>
        <header><strong id="font-export-title">{t.exportFont}</strong><span className="panel-help" tabIndex={0} role="img" aria-label={t.exportHelp} title={t.exportHelp}><Icon name="info"/></span><IconButton icon="close" label={messages[state.workspace.locale].cancel} disabled={busy} onClick={()=>dialog.current?.close()}/></header>
        <input aria-label={t.family} value={family} disabled={busy||!!state.source_font} maxLength={256} onChange={e=>{setFamily(e.target.value);setReport(null);}} autoFocus/>
        <select aria-label={t.outputFormat} value={format} disabled={busy} onChange={e=>{setFormat(e.target.value);setReport(null);}}>{fontOutputFormats.filter(([v])=>!state.source_font||v===state.source_font.extension||v==='woff2').map(([value,label])=><option key={value} value={value}>{value==='woff2'?w.label:value==='otf'&&state.source_font?'OpenType (.otf)':label}</option>)}</select>
        {format!=='cmap'&&<PostScriptFilename locale={state.workspace.locale} checked={postscriptName} onChange={setPostscriptName} disabled={busy}/>}
        {format==='woff2'&&<div className="woff2-options">
          {!state.source_font&&<label>{w.outline}<select aria-label={w.outline} disabled={busy} value={outline} onChange={e=>{setOutline(e.target.value);setReport(null);}}><option value="true_type">TrueType</option><option value="cff">CFF</option></select></label>}
          <label>{w.compression}<select aria-label={w.compression} disabled={busy} value={quality} onChange={e=>{setQuality(Number(e.target.value));setReport(null);}}>{([[1,w.fast],[5,w.balanced],[9,w.small],[11,w.maximum]] as const).map(([v,label])=><option key={v} value={v}>{label}</option>)}</select></label>
          <span className="panel-help" role="img" tabIndex={0} title={w.help} aria-label={w.help}><Icon name="info"/></span>
        </div>}
        {canComponents&&state.components.definitions.length>0&&<label className="component-export-option" title={t.componentExportHelp}><input type="checkbox" checked={components} disabled={busy} onChange={e=>{setComponents(e.target.checked);setReport(null);}}/>{t.exportComponents}<span className="panel-help" role="img" tabIndex={0} title={t.componentExportHelp} aria-label={t.componentExportHelp}><Icon name="info"/></span></label>}
        {format!=='cmap'&&!state.source_font&&<div className="hinting-policy"><Icon name="hinting"/>{canAuto?<select aria-label={hintingLabels[state.workspace.locale].title} value={auto?'auto':'none'} disabled={busy} onChange={e=>{setAuto(e.target.value==='auto');setReport(null);}}><option value="none">{hintingLabels[state.workspace.locale].project}</option><option value="auto">{autoCff?hintingLabels[state.workspace.locale].autoCff:hintingLabels[state.workspace.locale].auto}</option></select>:<small>{hintingLabels[state.workspace.locale].project}</small>}<span className="panel-help" tabIndex={0} title={hintingLabels[state.workspace.locale].projectHelp} aria-label={hintingLabels[state.workspace.locale].projectHelp}><Icon name="info"/></span></div>}
        {issues&&issueKinds.length>0&&<section className="export-preflight" aria-label={preflight.title}>
          <strong><Icon name="info"/>{preflight.title}</strong>
          <div className="preflight-filters">
            {issueKinds.map(filter=><button key={filter} type="button" disabled={busy}
              title={preflight.inspect}
              onClick={()=>{inspectAfterClose.current=filter;dialog.current?.close();}}>
              {preflight[filter]} · {issues[filter].length.toLocaleString()}
            </button>)}
          </div>
        </section>}
        {report&&<div className="woff2-report" role="status"><strong>{report.verified?(format==='woff2'?w.verified:({en:'Font file verified',ja:'フォントファイルの検証が完了しました',zh_cn:'字体文件验证完成'}[state.workspace.locale])):({en:'File saved',ja:'ファイルを保存しました',zh_cn:'文件已保存'}[state.workspace.locale])}</strong><span title={report.path}>{report.path}</span><small>{report.bytes.toLocaleString()} B</small></div>}
        {report?.reveal_in_finder&&<button type="button" disabled={busy} onClick={()=>void reveal()}>{finder.reveal}</button>}
        {error&&<p role="alert">{error}</p>}
        <button type="submit" disabled={busy||!family.trim()}><Icon name="download"/>{busy?t.loading:t.exportFont}</button>
      </form>
    </dialog>
  </>;
}
