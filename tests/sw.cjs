// The offline list must match the files the page loads and the package ships.
const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const on={},store=new Map();let online=true,down=0;
class Request{constructor(url,o={}){this.url=new URL(url,'https://game.test/play/').href;this.method='GET';this.mode=o.mode??'cors'}}
const reply=body=>({status:200,redirected:false,body,clone(){return reply(body)}});
const bare=u=>u.split('?')[0];
const cache={
 addAll:async l=>{for(const r of l)store.set(r.url,reply('first'))},
 put:async(r,v)=>{store.set(r.url,v)},
 match:async(r,o)=>{const u=new URL(r.url??r,'https://game.test/play/').href;return o?.ignoreSearch?[...store].find(([k])=>bare(k)===bare(u))?.[1]:store.get(u)},
};
vm.runInNewContext(fs.readFileSync('web/sw.js','utf8'),{Request,URL,caches:{open:async()=>cache},location:{origin:'https://game.test'},
 self:{addEventListener:(k,f)=>on[k]=f},fetch:async r=>{if(!online)throw new TypeError('offline');return down?{...reply('broken'),status:down}:reply('new '+r.url)}});
async function get(url,mode){
 let answer,later=[];
 on.fetch({request:new Request(url,{mode}),respondWith:p=>answer=p,waitUntil:p=>later.push(p)});
 const r=await answer;await Promise.all(later);return r;
}
(async()=>{
 let ready;on.install({waitUntil:p=>ready=p});await ready;
 const names=[...store.keys()].map(k=>k.replace('https://game.test/play/',''));
 const page=fs.readFileSync('web/index.html','utf8');
 for(const [,f] of page.matchAll(/(?:src="|href="|url\()([\w./-]+)/g))if(f!=='icons/apple-touch-icon.png')assert(names.includes(f),f);
 assert(names.includes(''));assert(names.includes('game.wasm'));
 // Online always answers with the network and keeps a copy; offline falls back to it.
 assert.equal((await get('touch.js')).body,'new https://game.test/play/touch.js');
 // A broken server is treated like a lost line, and its error page is never kept.
 down=503;
 assert.equal((await get('touch.js')).body,'new https://game.test/play/touch.js');
 assert.equal((await get('./','navigate')).body,'first');
 assert.equal((await get('missing.js')).status,503);
 // A file that is gone on purpose stays gone.
 down=404;
 assert.equal((await get('touch.js')).status,404);
 // Back up, the next request is answered by the server again.
 down=0;
 assert.equal((await get('./','navigate')).body,'new https://game.test/play/');
 online=false;
 assert.equal((await get('touch.js?rev=2')).body,'new https://game.test/play/touch.js');
 assert.equal((await get('save.js')).body,'first');
 assert.equal((await get('./?from=home','navigate')).body,'new https://game.test/play/');
 await assert.rejects(get('missing.js'));
})();
