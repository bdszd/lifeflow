const projects = [
  {id:"p1",name:"LifeFlow",description:"记录真实生活、项目过程与长期变化。",outline:"从记录对象与交互协议开始，逐步形成自己的生活档案。",tone:"green",symbol:"✳"},
  {id:"p2",name:"Euler Farm",description:"一个从土地、季节与日常生活慢慢生长出来的像素农场。",outline:"以淮河源附近的平原乡土环境为灵感，从秋种开始。",tone:"orange",symbol:"❋"},
  {id:"p3",name:"Rust 学习",description:"理解 Rust、后端架构与系统设计的学习脉络。",outline:"从具体项目出发，连接语言机制、网络与数据库。",tone:"blue",symbol:"⌘"}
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
  {id:"m4",project_id:"p3",activity_id:null,title:"开始系统学习 Rust",content:"从具体项目出发建立知识脉络。",marked_at:"2026-12-06"}
];
const STORAGE_KEY="lifeflow.demo.v1";
try{
  const saved=JSON.parse(localStorage.getItem(STORAGE_KEY)||"null");
  if(saved&&Array.isArray(saved.projects)&&Array.isArray(saved.activities)&&Array.isArray(saved.marks)){
    projects.splice(0,projects.length,...saved.projects);
    activities=saved.activities;
    marks=saved.marks;
  }
}catch(error){console.warn("LifeFlow 本地记录读取失败，继续使用演示数据。",error)}
function persistState(){
  try{localStorage.setItem(STORAGE_KEY,JSON.stringify({projects,activities,marks}))}
  catch(error){console.warn("LifeFlow 本地保存失败。",error)}
}
const $=s=>document.querySelector(s), all=s=>[...document.querySelectorAll(s)];
let selectedProjectId=null;
let selectedActivityId=null;
let selectedMarkId=null;
let markReturnPage="marks";
let pendingMarkActivityId=null;
const projectName=id=>projects.find(p=>p.id===id)?.name||"独立记录";
const escapeHtml=v=>String(v??"").replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const dateLabel=v=>v?new Date(v).toLocaleDateString("zh-CN",{month:"2-digit",day:"2-digit"}):"未记录时间";
const sortActivities=(a,b)=>(b.start_at||"").localeCompare(a.start_at||"");

function projectRow(p){return `<div class="project-row" data-project="${p.id}" role="button" tabindex="0"><div class="project-symbol symbol-${p.tone}">${p.symbol}</div><div class="project-row-main"><strong>${escapeHtml(p.name)}</strong><small>${escapeHtml(p.description||"暂无项目描述")}</small></div><span class="project-arrow">↗</span></div>`}
function activityRow(a){const d=dateLabel(a.start_at);return `<div class="activity-row activity-clickable" data-activity="${a.id}" role="button" tabindex="0"><div class="activity-date"><strong>${d==="未记录时间"?"—":d.slice(3)}</strong>${d==="未记录时间"?"":d.slice(0,2)+"月"}</div><div class="activity-copy"><strong>${escapeHtml(a.title)}</strong><small>${escapeHtml(projectName(a.project_id))} · ${a.start_at?.slice(11,16)||"时间未记录"}</small></div><span class="project-arrow">↗</span></div>`}
function render(){
  $("#stat-projects").textContent=projects.length;$("#stat-activities").textContent=activities.length;$("#stat-marks").textContent=marks.length;
  $("#project-count").textContent=projects.length+" 个项目";
  $("#overview-projects").innerHTML=projects.slice(0,3).map(projectRow).join("");
  $("#overview-activities").innerHTML=activities.slice().sort(sortActivities).slice(0,4).map(activityRow).join("");
  $("#overview-marks").innerHTML=marks.slice().sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||"")).slice(0,3).map(m=>`<article class="mark-card mark-clickable" data-mark="${m.id}" role="button" tabindex="0"><span class="mark-date">${escapeHtml(m.marked_at||"时间未记录")}</span><strong>${escapeHtml(m.title)}</strong><p>${escapeHtml(m.content||"尚未补充内容")}</p><span class="event-open">查看节点 ↗</span></article>`).join("");
  $("#all-projects").innerHTML=projects.map(p=>`<article class="project-card" data-project="${p.id}" role="button" tabindex="0" aria-label="查看项目 ${escapeHtml(p.name)}"><div class="project-card-top"><div class="project-symbol symbol-${p.tone}">${p.symbol}</div><span class="tag">持续记录</span></div><h3>${escapeHtml(p.name)}</h3><p>${escapeHtml(p.description||"还没有项目描述。")}</p><div class="project-card-footer"><span>${activities.filter(a=>a.project_id===p.id).length} 段活动</span><span>${marks.filter(m=>m.project_id===p.id).length} 个重要节点　↗</span></div></article>`).join("");
  const select=$("#timeline-project-filter"),old=select.value;
  select.innerHTML='<option value="all">所有项目</option>'+projects.map(p=>`<option value="${p.id}">${escapeHtml(p.name)}</option>`).join("");
  select.value=projects.some(p=>p.id===old)?old:"all";
  renderTimeline();renderMarks();renderAnalysis();
  if(selectedProjectId)renderProjectDetail();
  persistState();
}
function renderTimeline(){
  const mode=$(".segmented button.selected")?.dataset.filter||"all",selected=$("#timeline-project-filter").value;
  const rows=activities.filter(a=>(mode==="all"||(mode==="project"&&a.project_id)||(mode==="independent"&&!a.project_id))&&(selected==="all"||a.project_id===selected)).sort(sortActivities);
  const groups={};rows.forEach(a=>{const day=a.start_at?.slice(0,10)||"时间未记录";(groups[day]??=[]).push(a)});
  $("#timeline-list").innerHTML=Object.entries(groups).map(([day,items])=>`<div class="timeline-day"><div class="timeline-day-label"><strong>${day==="时间未记录"?"—":day.slice(8,10)}</strong>${day==="时间未记录"?day:day.slice(0,7)}</div><div class="timeline-events">${items.map(a=>`<article class="timeline-event activity-clickable" data-activity="${a.id}" role="button" tabindex="0"><strong>${escapeHtml(a.title)}</strong><p>${escapeHtml(a.content||"尚未补充内容")}</p><small>${escapeHtml(projectName(a.project_id))} · ${a.start_at?.slice(11,16)||"时间未记录"}${a.end_at?" – "+a.end_at.slice(11,16):""}</small><span class="event-open">查看详情 ↗</span></article>`).join("")}</div></div>`).join("")||'<p class="muted">这里还没有符合条件的活动记录。</p>';
}
function renderMarks(){
  $("#all-marks").innerHTML=marks.slice().sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||"")).map(m=>`<article class="large-mark mark-clickable" data-mark="${m.id}" role="button" tabindex="0"><div class="large-mark-icon">◇</div><div><h3>${escapeHtml(m.title)}</h3><p>${escapeHtml(m.content||"尚未补充内容")}</p><small>${escapeHtml(projectName(m.project_id))} · ${escapeHtml(m.marked_at||"时间未记录")}</small><span class="event-open">查看节点详情 ↗</span></div></article>`).join("")||'<p class="muted">还没有重要节点。</p>';
}
function renderAnalysis(){
  const heights=[34,52,41,75,58,88,48,68,93,57,76,45];
  $("#bar-chart").innerHTML=heights.map((h,i)=>`<div class="bar-group"><div class="bar" style="height:${h}%"></div><span>${i+1}周</span></div>`).join("");
  $("#analysis-legend").innerHTML=projects.map((p,i)=>`<div class="legend-item"><span>${escapeHtml(p.name)}</span><span>${[44,29,27][i]||0}%</span></div>`).join("");
}
function renderProjectDetail(){
  const p=projects.find(x=>x.id===selectedProjectId);if(!p)return;
  const rows=activities.filter(a=>a.project_id===p.id).sort(sortActivities);
  const milestones=marks.filter(m=>m.project_id===p.id).sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||""));
  $("#project-detail-content").innerHTML=`
    <div class="page-heading project-detail-heading"><div><p class="eyebrow">PROJECT / DETAIL</p><h1>${escapeHtml(p.name)}</h1><p class="subheading">${escapeHtml(p.description||"还没有项目描述。")}</p></div><div class="detail-actions"><button class="secondary-button" data-detail-action="activity">＋ 记录活动</button><button class="primary-button" data-detail-action="mark">◇ 添加节点</button></div></div>
    <div class="detail-stats">
      <article class="stat-card"><span>活动记录</span><strong>${rows.length}</strong><small>属于这个项目的经历</small></article>
      <article class="stat-card"><span>重要节点</span><strong>${milestones.length}</strong><small>主动标记的项目时刻</small></article>
      <article class="stat-card"><span>最近记录</span><strong class="detail-date">${rows[0]?escapeHtml(dateLabel(rows[0].start_at)):"—"}</strong><small>按活动开始时间排列</small></article>
    </div>
    <section class="panel detail-section"><div class="section-heading"><div><p class="eyebrow">PROJECT OUTLINE</p><h2>项目脉络</h2></div></div><p class="detail-outline">${escapeHtml(p.outline||"这条项目脉络还没有补充内容。")}</p></section>
    <div class="detail-columns">
      <section class="panel detail-section"><div class="section-heading"><div><p class="eyebrow">ACTIVITY HISTORY</p><h2>项目活动</h2></div><span class="muted">${rows.length} 条</span></div><div class="detail-record-list">${rows.map(a=>`<article class="detail-record activity-clickable" data-activity="${a.id}" role="button" tabindex="0"><span class="detail-record-date">${escapeHtml(dateLabel(a.start_at))} · ${a.start_at?.slice(11,16)||"时间未记录"}</span><strong>${escapeHtml(a.title)}</strong><p>${escapeHtml(a.content||"尚未补充内容")}</p><span class="event-open">查看活动 ↗</span></article>`).join("")||'<p class="empty-state">这个项目还没有活动记录。</p>'}</div></section>
      <section class="panel detail-section"><div class="section-heading"><div><p class="eyebrow">MILESTONES</p><h2>重要节点</h2></div><span class="muted">${milestones.length} 个</span></div><div class="detail-record-list">${milestones.map(m=>`<article class="detail-record milestone-record mark-clickable" data-mark="${m.id}" role="button" tabindex="0"><span class="detail-record-date">${escapeHtml(m.marked_at||"时间未记录")}</span><strong>${escapeHtml(m.title)}</strong><p>${escapeHtml(m.content||"尚未补充内容")}</p><span class="event-open">查看节点 ↗</span></article>`).join("")||'<p class="empty-state">还没有主动标记的重要节点。</p>'}</div></section>
    </div>`;
}
function formatDateTime(value){
  if(!value)return "未记录";
  const d=new Date(value);
  return Number.isNaN(d.getTime())?"未记录":d.toLocaleString("zh-CN",{year:"numeric",month:"long",day:"numeric",hour:"2-digit",minute:"2-digit"});
}
function renderActivityDetail(){
  const a=activities.find(item=>item.id===selectedActivityId);if(!a)return;
  const relatedMarks=marks.filter(m=>m.activity_id===a.id);
  const duration=a.start_at&&a.end_at?Math.max(0,Math.round((new Date(a.end_at)-new Date(a.start_at))/60000)):null;
  $("#activity-detail-content").innerHTML=`
    <div class="page-heading project-detail-heading">
      <div><p class="eyebrow">ACTIVITY / DETAIL</p><h1>${escapeHtml(a.title)}</h1><p class="subheading">${escapeHtml(projectName(a.project_id))} · 一段真实发生的经历</p></div>
      ${a.project_id?'<div class="detail-actions"><button class="primary-button" data-activity-action="mark">◇ 将这段活动标记为重要节点</button></div>':""}
    </div>
    <div class="detail-stats">
      <article class="stat-card"><span>开始时间</span><strong class="detail-date">${escapeHtml(formatDateTime(a.start_at))}</strong><small>活动开始</small></article>
      <article class="stat-card"><span>结束时间</span><strong class="detail-date">${escapeHtml(formatDateTime(a.end_at))}</strong><small>活动结束</small></article>
      <article class="stat-card"><span>持续时长</span><strong class="detail-date">${duration===null?"未记录":duration<60?duration+" 分钟":Math.floor(duration/60)+" 小时"+(duration%60?duration%60+" 分钟":"")}</strong><small>仅在起止时间都存在时计算</small></article>
    </div>
    <section class="panel detail-section">
      <div class="section-heading"><div><p class="eyebrow">WHAT HAPPENED</p><h2>活动内容</h2></div></div>
      <p class="detail-outline activity-content">${escapeHtml(a.content||"这段活动还没有补充具体内容。")}</p>
    </section>
    <div class="detail-columns">
      <section class="panel detail-section">
        <div class="section-heading"><div><p class="eyebrow">PROJECT CONTEXT</p><h2>所属项目</h2></div></div>
        ${a.project_id?'<button class="related-project-link" data-open-project="'+a.project_id+'">查看项目详情 ↗</button>': '<p class="empty-state">这是一段独立活动，没有归属于任何项目。</p>'}
      </section>
      <section class="panel detail-section">
        <div class="section-heading"><div><p class="eyebrow">LINKED MILESTONES</p><h2>关联的重要节点</h2></div><span class="muted">${relatedMarks.length} 个</span></div>
        <div class="detail-record-list">${relatedMarks.map(m=>`<article class="detail-record milestone-record mark-clickable" data-mark="${m.id}" role="button" tabindex="0"><span class="detail-record-date">${escapeHtml(m.marked_at||"时间未记录")}</span><strong>${escapeHtml(m.title)}</strong><p>${escapeHtml(m.content||"尚未补充内容")}</p><span class="event-open">查看节点 ↗</span></article>`).join("")||'<p class="empty-state">还没有与这段活动关联的重要节点。</p>'}</div>
      </section>
    </div>`;
}
function openActivity(id){if(!activities.some(a=>a.id===id))return;selectedActivityId=id;renderActivityDetail();$("#activity-back").onclick=()=>{if(selectedProjectId&&activities.find(a=>a.id===id)?.project_id===selectedProjectId)go("project-detail");else go("timeline")};go("activity-detail")}
function renderMarkDetail(){
  const m=marks.find(item=>item.id===selectedMarkId);if(!m)return;
  const activity=m.activity_id?activities.find(a=>a.id===m.activity_id):null;
  $("#mark-detail-content").innerHTML=`
    <div class="page-heading project-detail-heading">
      <div><p class="eyebrow">MILESTONE / DETAIL</p><h1>${escapeHtml(m.title)}</h1><p class="subheading">${escapeHtml(projectName(m.project_id))} · 一个人主动标记的重要时刻</p></div>
    </div>
    <div class="detail-stats">
      <article class="stat-card"><span>标记时间</span><strong class="detail-date">${escapeHtml(m.marked_at||"未记录")}</strong><small>这个节点被记录的时间</small></article>
      <article class="stat-card"><span>所属项目</span><strong class="detail-date">${escapeHtml(projectName(m.project_id))}</strong><small>节点所在的项目脉络</small></article>
      <article class="stat-card"><span>关联活动</span><strong class="detail-date">${activity?"已关联":"未关联"}</strong><small>${activity?"可查看对应活动":"该节点独立于具体活动"}</small></article>
    </div>
    <section class="panel detail-section">
      <div class="section-heading"><div><p class="eyebrow">WHY IT MATTERS</p><h2>节点记录</h2></div></div>
      <p class="detail-outline activity-content">${escapeHtml(m.content||"这个重要节点还没有补充具体内容。")}</p>
    </section>
    <div class="detail-columns">
      <section class="panel detail-section">
        <div class="section-heading"><div><p class="eyebrow">PROJECT CONTEXT</p><h2>所属项目</h2></div></div>
        <button class="related-project-link" data-open-project="${m.project_id}">查看项目详情 ↗</button>
      </section>
      <section class="panel detail-section">
        <div class="section-heading"><div><p class="eyebrow">RELATED ACTIVITY</p><h2>关联活动</h2></div></div>
        ${activity?`<article class="detail-record activity-clickable" data-activity="${activity.id}" role="button" tabindex="0"><span class="detail-record-date">${escapeHtml(dateLabel(activity.start_at))} · ${activity.start_at?.slice(11,16)||"时间未记录"}</span><strong>${escapeHtml(activity.title)}</strong><p>${escapeHtml(activity.content||"尚未补充内容")}</p><span class="event-open">查看活动 ↗</span></article>`:'<p class="empty-state">这个节点没有关联具体活动。</p>'}
      </section>
    </div>`;
}
function openMark(id,returnPage=null){
  if(!marks.some(m=>m.id===id))return;
  const activePage=document.querySelector(".page.active")?.id||"page-marks";
  markReturnPage=returnPage||activePage.replace("page-","");
  if(markReturnPage==="mark-detail")markReturnPage="marks";
  selectedMarkId=id;renderMarkDetail();
  $("#mark-back").onclick=()=>go(markReturnPage);
  go("mark-detail");
}
function go(page){
  all(".page").forEach(el=>el.classList.toggle("active",el.id==="page-"+page));
  all(".nav-item").forEach(el=>el.classList.toggle("active",el.dataset.page===(page==="project-detail"?"projects":page)));
  $("#breadcrumb-current").textContent=({"overview":"总览","projects":"项目","project-detail":"项目详情","activity-detail":"活动详情","mark-detail":"节点详情","timeline":"活动时间轴","marks":"重要节点","analysis":"回顾与分析"})[page]||"LifeFlow";
  window.scrollTo({top:0,behavior:"smooth"});
}
function openProject(id){if(!projects.some(p=>p.id===id))return;selectedProjectId=id;renderProjectDetail();go("project-detail")}
function openDialog(type,projectId=null,activityId=null){
  pendingMarkActivityId=type==="mark"?activityId:null;
  const form=$("#record-form");form.reset();$("#record-type").value=type;
  const config={project:{title:"新建项目",project:false,content:true,time:false,mark:false},activity:{title:"记录一段活动",project:true,content:true,time:true,mark:false},mark:{title:"添加重要节点",project:true,content:true,time:false,mark:true}};
  const c=config[type];$("#dialog-title").textContent=c.title;$("#project-field").hidden=!c.project;$("#content-field").hidden=!c.content;$("#time-fields").hidden=!c.time;$("#mark-date-field").hidden=!c.mark;
  $("#record-project").innerHTML=projects.map(p=>`<option value="${p.id}">${escapeHtml(p.name)}</option>`).join("");
  if(type==="activity"){$("#record-project").insertAdjacentHTML("afterbegin",'<option value="">独立活动（不属于项目）</option>');$("#record-project").value=""}
  if(projectId)$("#record-project").value=projectId;
  $("#record-dialog").showModal();
}
all(".nav-item").forEach(b=>b.addEventListener("click",()=>go(b.dataset.page)));
all("[data-go]").forEach(b=>b.addEventListener("click",()=>go(b.dataset.go)));
all("[data-action]").forEach(b=>b.addEventListener("click",()=>openDialog(b.dataset.action==="new-project"?"project":b.dataset.action==="new-mark"?"mark":"activity")));
all("[data-close]").forEach(b=>b.addEventListener("click",()=>$("#record-dialog").close()));
all(".segmented button").forEach(b=>b.addEventListener("click",()=>{all(".segmented button").forEach(x=>x.classList.toggle("selected",x===b));renderTimeline()}));
$("#timeline-project-filter").addEventListener("change",renderTimeline);
$("#record-form").addEventListener("submit",e=>{
  e.preventDefault();const type=$("#record-type").value,title=$("#record-title").value.trim(),content=$("#record-content").value.trim(),project_id=$("#record-project").value||null;
  if(!title)return;
  if(type==="project")projects.unshift({id:crypto.randomUUID(),name:title,description:content,outline:"",tone:"green",symbol:"✳"});
  if(type==="activity"){
    const start_at=$("#record-start").value||null,end_at=$("#record-end").value||null;
    if(start_at&&end_at&&new Date(end_at)<new Date(start_at)){alert("结束时间不能早于开始时间。");return}
    activities.unshift({id:crypto.randomUUID(),title,content,project_id,start_at,end_at});
  }
  if(type==="mark"){if(!project_id){alert("重要节点必须选择所属项目。");return}marks.unshift({id:crypto.randomUUID(),title,content,project_id,activity_id:pendingMarkActivityId,marked_at:$("#record-marked").value||null})}
  $("#record-dialog").close();pendingMarkActivityId=null;render();
  if(type==="project")go("projects");
  if((type==="activity"||type==="mark")&&selectedProjectId&&project_id===selectedProjectId)go("project-detail");
});
document.addEventListener("click",e=>{
  const mark=e.target.closest("[data-mark]");if(mark){openMark(mark.dataset.mark);return}
  const activity=e.target.closest("[data-activity]");if(activity){openActivity(activity.dataset.activity);return}
  const relatedProject=e.target.closest("[data-open-project]");if(relatedProject){openProject(relatedProject.dataset.openProject);return}
  const activityAction=e.target.closest("[data-activity-action]");if(activityAction&&selectedActivityId){const a=activities.find(x=>x.id===selectedActivityId);openDialog("mark",a?.project_id,selectedActivityId);return}
  const card=e.target.closest("[data-project]");if(card){openProject(card.dataset.project);return}
  const action=e.target.closest("[data-detail-action]");if(action&&selectedProjectId)openDialog(action.dataset.detailAction,selectedProjectId);
});
document.addEventListener("keydown",e=>{if((e.key==="Enter"||e.key===" ")&&e.target.matches("[data-project][role=button], [data-activity][role=button], [data-mark][role=button]")){e.preventDefault();e.target.matches("[data-mark]")?openMark(e.target.dataset.mark):e.target.matches("[data-activity]")?openActivity(e.target.dataset.activity):openProject(e.target.dataset.project)}});
$("#today-label").textContent=new Date().toLocaleDateString("zh-CN",{year:"numeric",month:"long",day:"numeric",weekday:"short"});
render();
