import React from 'react';
import './styles/global.css';
import { createRoot } from 'react-dom/client';
import Workbench from './app/Workbench';
import { getLocale, t } from './i18n';
import { api } from './shared/tauri-bridge';
const root = createRoot(document.getElementById('root')!);
document.documentElement.lang = getLocale();
void api.manager
  .setLocale(getLocale())
  .then((result) => {
    if (!result.ok) throw Error(result.error);
    root.render(<Workbench />);
  })
  .catch((error) =>
    root.render(
      <p role="alert">
        {t('操作失敗')}：{t(String(error))}
      </p>,
    ),
  );
