import { t } from '../i18n';
import { useEffect, useState } from 'react';

/**
 * The one-line message at the left of the bottom tray. Results fade out after 8 s; errors stay
 * until the next message replaces them.
 */
export function useTrayMessage() {
  const [message, setText] = useState(t('載入專案…')),
    [isError, setIsError] = useState(false);
  useEffect(() => {
    if (!message || isError) return;
    const timer = setTimeout(() => {
      setIsError(false);
      setText('');
    }, 8000);
    return () => clearTimeout(timer);
  }, [message, isError]);
  const setMessage = (text: string) => {
      setIsError(false);
      setText(text);
    },
    showError = (e: unknown) => {
      setIsError(true);
      setText(t(String(e)));
    };
  return { message, setMessage, showError };
}
