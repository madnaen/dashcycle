import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import en from './en.json';
import id from './id.json';
import zh from './zh.json';
import es from './es.json';
import ja from './ja.json';
import fr from './fr.json';

i18n.use(initReactI18next).init({
  resources: {
    en: { translation: en },
    id: { translation: id },
    zh: { translation: zh },
    es: { translation: es },
    ja: { translation: ja },
    fr: { translation: fr },
  },
  lng: 'id',
  fallbackLng: 'en',
  interpolation: {
    escapeValue: false,
  },
});

export default i18n;
