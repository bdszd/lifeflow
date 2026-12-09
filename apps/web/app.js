const projects = [
  {id:"p1",name:"LifeFlow",description:"记录真实生活、项目过程与长期变化。",outline:"从记录对象与交互协议开始，逐步形成自己的生活档案。",tone:"green",symbol:"✳",activities:5,marks:2},
  {id:"p2",name:"Euler Farm",description:"一个从土地、季节与日常生活慢慢生长出来的像素农场。",outline:"以淮河源附近的平原乡土环境为灵感，从秋种开始。",tone:"orange",symbol:"❋",activities:4,marks:1},
  {id:"p3",name:"Rust 学习",description:"理解 Rust、后端架构与系统设计的学习脉络。",outline:"从具体项目出发，连接语言机制、网络与数据库。",tone:"blue",symbol:"⌘",activities:3,marks:1}
];
let activities = [
  {id:"a1",title:"梳理 LifeFlow 的交互协议",content:"明确 Project、Activity、Mark 的职责，以及 W / R / Review 的使用方式。",project_id:"p1",start_at:"2026-12-10T09:30",end_at:"2026-12-10T10:40"},
  {id:"a2",title:"完成 API 基础结构",content:"建立 Project、Activity、Mark 三个模块及其基础读写接口。",project_id:"p1",start_at:"2026-12-09T15:00",end_at:"2026-12-09T17:10"},
  {id:"a3",title:"整理农场世界的季节设定",content:"确定从秋种时期开始，参考淮河源附近的平原环境。",project_id:"p2",start_at:"2026-12-09T11:00",end_at:"2026-12-09T12:15"},
  {id:"a4",title:"学习 Rust 异步与线程模型",content:"从线程池和运行时调度的区别切入。",project_id:"p3",start_at:"2026-12-08T19:00",end_at:"2026-12-08T20:30"},
  {id:"a5",title:"记录一次散步",content:"没有特别的目的，出去走了走。",project_id:null,start_at:"2026-12-08T16:00",end_at:"2026-12-08T16:35"}
];
let marks = [
  {id:"m1",project_id:"p1",activity_id:"a2",title:"LifeFlow 后端基础结构建立",content:"三个核心业务模块已经具备最初的 API 和 Repository 边界。",marked_at:"2026-12-09"},
  {id:"m2",project_id:"p1",activity_id:null,title:"确定 LifeFlow 的记录理念",content:"明确它不是任务管理器，而是记录真实发生的事情。",marked_at:"2026-12-08"},
  {id:"m3",project_id:"p2",activity_id:null,title:"确定从秋种季节开始",content:"世界从秋季开始，地理环境参考淮河源附近的平原。",marked_at:"2026-12-09"},
  {id:"m4",project_id:"p3",activity_id:null,title:"开始系统学习 Rust",content:"从项目中的真实问题出发建立知识脉络。",marked_at:"2026-12-06"}
];
const $ = (s)=>document.querySelector(s);
const $$ = (s)=>[...document.querySelectorAll(s)];
const projectName = id=>projects.find(p=>p.id===id)?.name || "独立记录";
const dateLabel = value=>value?new Date(value).toLocaleDateString("zh-CN",{month:"2-digit",day:"2-digit"}):"未记录时间";
const escapeHtml = value=>String(value??"").replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
function render(){
  $("#stat-projects").textContent=projects.length;$("#stat-activities").textContent=activities.length;$("#stat-marks").textContent=marks.length;
  $("#project-count").textContent=projects.length+" 个项目";
  $("#overview-projects").innerHTML=projects.slice(0,3).map(p=>`<div class="project-row" data-project="${p.id}"><div class="project-symbol symbol-${p.tone}">${p.symbol}</div><div class="project-row-main"><strong>${escapeHtml(p.name)}</strong><small>${escapeHtml(p.description)}</small></div><span class="project-arrow">↗</span></div>`).join("");
  $("#overview-activities").innerHTML=activities.slice().sort((a,b)=>b.start_at.localeCompare(a.start_at)).slice(0,4).map(activityRow).join("");
  $("#overview-marks").innerHTML=marks.slice(0,3).map(m=>`<article class="mark-card"><span class="mark-date">${dateLabel(m.marked_at)}</span><strong>${escapeHtml(m.title)}</strong><p>${escapeHtml(m.content||"尚未补充内容")}</p></article>`).join("");
  $("#all-projects").innerHTML=projects.map(p=>`<article class="project-card" data-project="${p.id}"><div class="project-card-top"><div class="project-symbol symbol-${p.tone}">${p.symbol}</div><span class="tag">持续记录</span></div><h3>${escapeHtml(p.name)}</h3><p>${escapeHtml(p.description||"还没有项目描述。")}</p><div class="project-card-footer"><span>${activities.filter(a=>a.project_id===p.id).length} 段活动</span><span>${marks.filter(m=>m.project_id===p.id).length} 个重要节点　↗</span></div></article>`).join("");
  const projectSelect=$("#timeline-project-filter");const old=projectSelect.value;
  projectSelect.innerHTML='<option value="all">所有项目</option>'+projects.map(p=>`<option value="${p.id}">${escapeHtml(p.name)}</option>`).join("");projectSelect.value=old||"all";
  renderTimeline();renderMarks();renderAnalysis();
}
function activityRow(a){return `<div class="activity-row"><div class="activity-date"><strong>${dateLabel(a.start_at).slice(3)}</strong>${dateLabel(a.start_at).slice(0,2)}月</div><div class="activity-copy"><strong>${escapeHtml(a.title)}</strong><small>${escapeHtml(projectName(a.project_id))} · ${a.start_at?.slice(11,16)||"时间未记录"}</small></div></div>`}
function renderTimeline(){
  const mode=$(".segmented button.selected")?.dataset.filter||"all";const selected=$("#timeline-project-filter").value;
  let rows=activities.filter(a=>(mode==="all"||(mode==="project"&&a.project_id)||(mode==="independent"&&!a.project_id))&&(selected==="all"||a.project_id===selected)).sort((a,b)=>b.start_at.localeCompare(a.start_at));
  const groups={};rows.forEach(a=>{const day=a.start_at?.slice(0,10)||"时间未记录";(groups[day]??=[]).push(a)});
  $("#timeline-list").innerHTML=Object.entries(groups).map(([day,items])=>`<div class="timeline-day"><div class="timeline-day-label"><strong>${day==="时间未记录"?"—":day.slice(8,10)}</strong>${day==="时间未记录"?day:day.slice(0,7)}</div><div class="timeline-events">${items.map(a=>`<article class="timeline-event"><strong>${escapeHtml(a.title)}</strong><p>${escapeHtml(a.content||"尚未补充内容")}</p><small>${escapeHtml(projectName(a.project_id))} · ${a.start_at?.slice(11,16)||"时间未记录"}${a.end_at?" – "+a.end_at.slice(11,16):""}</small></article>`).join("")}</div></div>`).join("")||'<p class="muted">这里还没有符合条件的活动记录。</p>';
}
function renderMarks(){$("#all-marks").innerHTML=marks.slice().sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||"")).map(m=>`<article class="large-mark"><div class="large-mark-icon">◇</div><div><h3>${escapeHtml(m.title)}</h3><p>${escapeHtml(m.content||"尚未补充内容")}</p><small>${escapeHtml(projectName(m.project_id))} · ${m.marked_at||"时间未记录"}</small></div></article>`).join("")||'<p class="muted">还没有重要节点。</p>'}
function renderAnalysis(){
  const heights=[34,52,41,75,58,88,48,68,93,57,76,45];$("#bar-chart").innerHTML=heights.map((h,i)=>`<div class="bar-group"><div class="bar" style="height:${h}%"></div><span>${i+1}周</span></div>`).join("");
  $("#analysis-legend").innerHTML=projects.map((p,i)=>`<div class="legend-item"><span>${escapeHtml(p.name)}</span><span>${[44,29,27][i]||0}%</span></div>`).join("");
}
function go(page){$$(".page").forEach(el=>el.classList.toggle("active",el.id==="page-"+page));$$(".nav-item").forEach(el=>el.classList.toggle("active",el.dataset.page===page));const label=({overview:"总览",projects:"项目",timeline:"活动时间轴",marks:"重要节点",analysis:"回顾与分析"})[page];$("#breadcrumb-current").textContent=label;window.scrollTo({top:0,behavior:"smooth"})}
function openDialog(type){
  const dialog=$("#record-dialog"),form=$("#record-form");form.reset();$("#record-type").value=type;
  const config={project:{title:"新建项目",project:false,content:true,time:false,mark:false},activity:{title:"记录一段活动",project:true,content:true,time:true,mark:false},mark:{title:"添加重要节点",project:true,content:true,time:false,mark:true}};
  const c=config[type];$("#dialog-title").textContent=c.title;$("#project-field").hidden=!c.project;$("#content-field").hidden=!c.content;$("#time-fields").hidden=!c.time;$("#mark-date-field").hidden=!c.mark;
  $("#record-project").innerHTML=projects.map(p=>`<option value="${p.id}">${escapeHtml(p.name)}</option>`).join("");
  if(type==="activity"){$("#record-project").insertAdjacentHTML("afterbegin",'<option value="">独立活动（不属于项目）</option>');$("#record-project").value="";}
  dialog.showModal();
}
$$(".nav-item").forEach(b=>b.addEventListener("click",()=>go(b.dataset.page)));
$$("[data-go]").forEach(b=>b.addEventListener("click",()=>go(b.dataset.go)));
$$("[data-action]").forEach(b=>b.addEventListener("click",()=>openDialog(b.dataset.action==="new-project"?"project":b.dataset.action==="new-mark"?"mark":"activity")));
$$("[data-close]").forEach(b=>b.addEventListener("click",()=>$("#record-dialog").close()));
$$(".segmented button").forEach(b=>b.addEventListener("click",()=>{$$(".segmented button").forEach(x=>x.classList.toggle("selected",x===b));renderTimeline()}));
$("#timeline-project-filter").addEventListener("change",renderTimeline);
$("#record-form").addEventListener("submit",e=>{
  e.preventDefault();const type=$("#record-type").value,title=$("#record-title").value.trim(),content=$("#record-content").value.trim(),project_id=$("#record-project").value||null;
  if(!title)return;
  if(type==="project"){projects.unshift({id:crypto.randomUUID(),name:title,description:content,outline:"",tone:"green",symbol:"✳"});}
  if(type==="activity"){activities.unshift({id:crypto.randomUUID(),title,content,project_id,start_at:$("#record-start").value,end_at:$("#record-end").value});}
  if(type==="mark"){if(!project_id){alert("重要节点必须选择所属项目。");return}marks.unshift({id:crypto.randomUUID(),title,content,project_id,activity_id:null,marked_at:$("#record-marked").value});}
  $("#record-dialog").close();render();
});
document.addEventListener("click",e=>{const card=e.target.closest("[data-project]");if(card){const p=projects.find(x=>x.id===card.dataset.project);if(p){alert(p.name+"\n\n"+(p.description||"暂无描述")+"\n\n项目详情与编辑能力将在后续版本接入。")}}});
$("#today-label").textContent=new Date().toLocaleDateString("zh-CN",{year:"numeric",month:"long",day:"numeric",weekday:"short"});
render();