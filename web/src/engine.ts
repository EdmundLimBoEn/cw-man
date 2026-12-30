export type Settings = {wpm:number;effective:number;pitch:number;spacing:number;filter:number;difficulty:number;air:boolean;band:number;tolerance:number;mode:"straight"|"A"|"B";call:string;name:string;koch:boolean;shuffle:boolean;preset:string}
export type Level = {title:string;items:string[];challenge:boolean;kind:string}
export type Training = {progress:object;session:object;target:string;pattern:string;items:string[];rings:Record<string,number>;correct:boolean|null;complete:boolean;failed:boolean;mistakes:number;wpm:number;attempts:number;hits:number}
export type Contact = {state:object;phase:"receive"|"checked"|"send"|"done";partner:string;rx:string;tx:string;wpm:number;feedback:string;accepted:boolean;accuracy:number;yours:string;sent:string}
export type Decoded = {text:string;pattern:string;wpm:number;ratio:number;spacing:number;timingOk:boolean;errors:number[]}
export function ask<T>(_req:object):T {throw Error()}
export function pcm(_req:object):Float32Array {throw Error()}
