import './css/main.css';

import Aurelia, { ConsoleSink, LoggerConfiguration, LogLevel } from 'aurelia';
import { BlakConfiguration } from '@blackcube/aurelia-kit';
import { PrismjsConfiguration } from '@blackcube/aurelia-bridge-prismjs';
import {Enhance} from "./app/enhance";
import * as globalAttributes from './app/attributes/index';

declare var webpackBaseUrl: string;
declare var __webpack_public_path__: string;
// webpack only: vite resolves its files from the URL of the module
if (typeof __webpack_public_path__ !== 'undefined') {
    if ((window as any).webpackBaseUrl) {
        __webpack_public_path__ = webpackBaseUrl;
    } else {
        __webpack_public_path__ = '';
    }
}

// webpack defines PRODUCTION, vite defines APP_MODE
declare var PRODUCTION: boolean;
declare var APP_MODE: string;
const isProduction = (typeof PRODUCTION !== 'undefined' && PRODUCTION === true)
    || (typeof APP_MODE !== 'undefined' && APP_MODE === 'production');

const page = globalThis['document'].body as HTMLElement;
const au = new Aurelia();

if (isProduction === false) {
    au.register(LoggerConfiguration.create({
        level: LogLevel.trace,
        colorOptions: 'colors',
        sinks: [ConsoleSink]
    }));
} else {
    au.register(LoggerConfiguration.create({
        level: LogLevel.error,
        colorOptions: 'colors',
        sinks: [ConsoleSink]
    }));
}
au.register(BlakConfiguration);
au.register(PrismjsConfiguration);
au.register(globalAttributes);
au.enhance({
    host: page,
    component: Enhance
});
