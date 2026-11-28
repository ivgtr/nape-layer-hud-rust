const $ = id => document.getElementById(id);
for (let i=0;i<8;i++) $('segments').append(document.createElement('span'));
function render(v){
  const known=Number.isInteger(v.layer)&&v.layer>=0&&v.layer<8;
  $('number').textContent=known?String(v.layer).padStart(2,'0'):'--';
  $('label').textContent=known?'LAYER '+v.layer:'LAYER UNKNOWN';
  $('name').textContent=v.name;
  $('source').textContent='NAPE PRO · '+v.source;
  [...$('segments').children].forEach((el,i)=>el.classList.toggle('active',known&&i===v.layer));
}
(async()=>{
  if(!window.__TAURI__)return;
  await window.__TAURI__.event.listen('layer-state',e=>render(e.payload));
  render(await window.__TAURI__.core.invoke('current'));
})().catch(console.error);
