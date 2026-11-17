import type {Locale} from './types';

const labels = {
  en: ['Use PostScript name as filename', 'Uses the embedded PostScript name when it is suitable for a filename. Otherwise uses the usual filename.'],
  ja: ['ファイル名にPostScript名を使う', 'フォント内のPostScript名をファイル名に使います。名前がない場合やファイル名に使えない場合は、通常の名前を使います。'],
  zh_cn: ['使用 PostScript 名称作为文件名', '使用字体内的 PostScript 名称。名称缺失或不适合作为文件名时，使用默认文件名。'],
};

export function PostScriptFilename({locale, checked, onChange, disabled}: {
  locale: Locale;
  checked: boolean;
  onChange: (checked: boolean) => void;
  disabled?: boolean;
}) {
  const [label, help] = labels[locale];
  return <label className="postscript-filename" title={help}>
    <input type="checkbox" checked={checked} disabled={disabled} onChange={event => onChange(event.target.checked)}/>
    {label}
  </label>;
}
