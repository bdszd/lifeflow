const projects = [];
let activities = [];
let marks = [];

let trash = [];
let timelineActivities = [];
let timelineProjects = [];
let timelineTags = [];
let timelineRequestSequence = 0;
let projectListRequestSequence = 0;
let projectDetailRequestSequence = 0;
let backendProjectIds = new Set();
let backendActivityIds = new Set();
let backendActivityTrash = [];
let backendMarkTrash = [];
let tags = [];
let marksByProject = false;
let projectCalendarProjectId = null;
let projectCalendarMonth = "";
let projectCalendarSelectedDate = "";
let projectTrajectoryProjectId = null;
let projectTrajectorySelectedDate = null;

const $ = selector => document.querySelector(selector);
const all = selector => [...document.querySelectorAll(selector)];
const today = () => localDateString(new Date());
function localDateString(date) {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}
function parseLocalDate(value) {
  const [y, m, d] = value.split("-").map(Number);
  return new Date(y, m - 1, d);
}
function shiftDate(value, amount) {
  const date = parseLocalDate(value);
  date.setDate(date.getDate() + amount);
  return localDateString(date);
}
function persistState() {
  // All durable LifeFlow records and taxonomy are stored by the API.
}
const escapeHtml = value => String(value ?? "").replace(/[&<>"']/g, char => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[char]));
const projectPalette = [
  {tone:"mint",symbol:"◈"},
  {tone:"lavender",symbol:"✳"},
  {tone:"softgreen",symbol:"✦"},
  {tone:"lemon",symbol:"◉"},
  {tone:"sage",symbol:"⌘"},
  {tone:"sky",symbol:"⬡"},
  {tone:"periwinkle",symbol:"✧"},
  {tone:"aqua",symbol:"❖"},
  {tone:"lilac",symbol:"⊹"},
  {tone:"pink",symbol:"◌"},
  {tone:"peach",symbol:"✺"},
  {tone:"leaf",symbol:"◇"}
];
function projectAppearance(project) {
  const key = String(project?.id || project?.name || "lifeflow");
  let hash = 2166136261;
  for (let i = 0; i < key.length; i++) {
    hash ^= key.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  const index = (hash >>> 0) % projectPalette.length;
  return projectPalette[index];
}
const withProjectAppearance = project => ({...project, ...projectAppearance(project)});
const projectById = id => projects.find(project => project.id === id) || timelineProjects.find(project => project.id === id);
const projectName = id => projectById(id)?.name || "未知项目";
const isArchivedProject = id => Boolean(projectById(id)?.archived_at);
const activityById = id => activities.find(activity => activity.id === id) || timelineActivities.find(activity => activity.id === id);
const hasExplicitTimezone = value => /(?:Z|[+-]\d{2}:\d{2})$/i.test(String(value || ""));
const dateText = value => {
  if (!value) return "时间未记录";
  const date = hasExplicitTimezone(value) ? new Date(value) : parseLocalDate(value.slice(0, 10));
  return date.toLocaleDateString("zh-CN", {year:"numeric",month:"long",day:"numeric",weekday:"long"});
};
const timeText = value => {
  if (!value) return "时间未记录";
  if (hasExplicitTimezone(value)) return new Date(value).toLocaleTimeString("zh-CN", {hour:"2-digit",minute:"2-digit",hour12:false});
  return value.slice(11, 16);
};
const sortActivities = (a, b) => (a.start_at || "9999").localeCompare(b.start_at || "9999");

let currentPage = "today";
let selectedDate = today();
let calendarMonth = today().slice(0, 7);
let selectedProjectId = null;
let selectedManagementProjectId = null;
let projectDetailReturnPage = "projects";
let managementDayState = { projectId: null, date: "", note: "", entries: [], summary: "" };
let selectedActivityId = null;
let selectedMarkId = null;
let activityReturnPage = "today";
let markReturnPage = "marks";

const pageStateStorageKey = "lifeflow:last-page-state:v1";
const validPages = new Set([
  "management","management-project-detail","today","projects","project-detail",
  "activity-detail","marks","mark-detail","review","trash","tags","archive"
]);
function restoreSavedPageState() {
  try {
    const saved = JSON.parse(localStorage.getItem(pageStateStorageKey) || "null");
    if (!saved || !validPages.has(saved.page)) return;
    currentPage = saved.page;
    selectedProjectId = saved.selectedProjectId ?? null;
    selectedManagementProjectId = saved.selectedManagementProjectId ?? null;
    projectDetailReturnPage = saved.projectDetailReturnPage || "projects";
    selectedActivityId = saved.selectedActivityId ?? null;
    selectedMarkId = saved.selectedMarkId ?? null;
    activityReturnPage = saved.activityReturnPage || "today";
    markReturnPage = saved.markReturnPage || "marks";
    if (typeof saved.managementDate === "string" && /^\d{4}-\d{2}-\d{2}$/.test(saved.managementDate) && selectedManagementProjectId) {
      managementDayState = readManagementDay(selectedManagementProjectId, saved.managementDate);
    }
    if (typeof saved.selectedDate === "string" && /^\d{4}-\d{2}-\d{2}$/.test(saved.selectedDate)) {
      selectedDate = saved.selectedDate;
      calendarMonth = selectedDate.slice(0, 7);
    }
  } catch (error) {
    console.warn("恢复上次页面状态失败：", error);
  }
}
function persistPageState(state = capturePageState()) {
  try { localStorage.setItem(pageStateStorageKey, JSON.stringify(state)); }
  catch (error) { console.warn("保存当前页面状态失败：", error); }
}
restoreSavedPageState();

let pageHistoryInitialized = false;
let pageHistoryIndex = Number.isInteger(history.state?.historyIndex) ? history.state.historyIndex : 0;
function capturePageState() {
  return {
    lifeflowPage: true,
    historyIndex: pageHistoryIndex,
    page: currentPage,
    selectedProjectId,
    selectedManagementProjectId,
    managementDate: managementDayState.projectId === selectedManagementProjectId ? managementDayState.date : "",
    projectDetailReturnPage,
    selectedActivityId,
    selectedMarkId,
    activityReturnPage,
    markReturnPage,
    selectedDate
  };
}
function showPage(page, options = {}) {
  const previousPage = currentPage;
  currentPage = page;
  if (!options.fromHistory) {
    const state = {...capturePageState(), historyIndex:pageHistoryIndex};
    if (!pageHistoryInitialized) {
      history.replaceState(state, "", location.href);
      pageHistoryInitialized = true;
    } else {
      const currentState = history.state;
      const sameView = currentState?.lifeflowPage &&
        currentState.page === state.page &&
        currentState.selectedProjectId === state.selectedProjectId &&
        currentState.selectedManagementProjectId === state.selectedManagementProjectId &&
        currentState.managementDate === state.managementDate &&
        currentState.projectDetailReturnPage === state.projectDetailReturnPage &&
        currentState.selectedActivityId === state.selectedActivityId &&
        currentState.selectedMarkId === state.selectedMarkId &&
        currentState.activityReturnPage === state.activityReturnPage &&
        currentState.markReturnPage === state.markReturnPage;
      if (sameView) history.replaceState(state, "", location.href);
      else {
        pageHistoryIndex += 1;
        state.historyIndex = pageHistoryIndex;
        history.pushState(state, "", location.href);
      }
    }
  }
  persistPageState();
  all(".page").forEach(section => section.classList.toggle("active", section.id === `page-${page}`));
  all(".nav-item").forEach(button => button.classList.toggle("active", button.dataset.page === page || (page === "project-detail" && button.dataset.page === "projects")));
  const labels = {management:"项目管理","management-project-detail":"项目管理",today:"时间轴",projects:"项目","project-detail":"项目", "activity-detail":"活动",marks:"重要节点","mark-detail":"重要节点",review:"回顾",trash:"回收站",tags:"标签管理",archive:"归档"};
  $("#breadcrumb-current").textContent = labels[page] || "LifeFlow";
  if (page === "management") { renderManagement(); loadProjectsFromApi(); }
  if (page === "management-project-detail") renderManagementProjectDetail();
  if (page === "today") renderToday();
  if (page === "projects") { renderProjects(); loadProjectsFromApi(); }
  if (page === "project-detail") {
    if (projectById(selectedProjectId)) {
      renderProjectDetail();
      loadProjectDetailFromApi(selectedProjectId);
    } else {
      const content = $("#project-detail-content");
      if (content) content.innerHTML = '<div class="empty-state"><strong>正在恢复项目…</strong><p>正在读取这个项目的记录。</p></div>';
      // On a full page reload the in-memory project list is empty. Restore it
      // before rendering the selected detail, otherwise the detail renderer
      // mistakes an unloaded project for a missing one and sends the user home.
      loadProjectsFromApi();
    }
  }
  if (page === "activity-detail") renderActivityDetail();
  if (page === "marks") { renderMarks(); loadReviewDataFromApi(); }
  if (page === "mark-detail") renderMarkDetail();
  if (page === "review") { renderReview(); loadReviewDataFromApi(); }
  if (page === "trash") { renderTrash(); loadDeletedActivitiesFromApi(); }
  if (page === "tags") { renderTags(); loadTagsFromApi(); }
  if (page === "archive") { renderArchive(); loadProjectsFromApi(); }
  updateTrashCount();
}

window.addEventListener("popstate", event => {
  const state = event.state;
  if (Number.isInteger(state?.historyIndex)) pageHistoryIndex = state.historyIndex;
  if (!state?.lifeflowPage || !state.page) return;
  selectedProjectId = state.selectedProjectId ?? selectedProjectId;
  selectedManagementProjectId = state.selectedManagementProjectId ?? selectedManagementProjectId;
  projectDetailReturnPage = state.projectDetailReturnPage || "projects";
  selectedActivityId = state.selectedActivityId ?? selectedActivityId;
  selectedMarkId = state.selectedMarkId ?? selectedMarkId;
  activityReturnPage = state.activityReturnPage || "today";
  markReturnPage = state.markReturnPage || "marks";
  selectedDate = state.selectedDate || selectedDate;
  if (typeof state.managementDate === "string" && /^\d{4}-\d{2}-\d{2}$/.test(state.managementDate) && selectedManagementProjectId) {
    managementDayState = readManagementDay(selectedManagementProjectId, state.managementDate);
  }
  showPage(state.page, {fromHistory:true});
});

function openGlobalSearch() {
  const dialog = $("#search-dialog");
  if (!dialog.open) dialog.showModal();
  renderSearchResults($("#global-search-input").value);
  requestAnimationFrame(() => $("#global-search-input").focus());
}
function renderSearchResults(rawQuery) {
  const query = rawQuery.trim().toLocaleLowerCase();
  const container = $("#search-results");
  if (!query) { container.innerHTML = '<p class="search-empty">输入关键词，寻找走过的片段。</p>'; return; }
  const includes = value => String(value ?? "").toLocaleLowerCase().includes(query);
  const projectRows = projects.filter(p => !p.archived_at && [p.name,p.description,p.outline].some(includes)).slice(0,6);
  const activityRows = activities.filter(a => !isArchivedProject(a.project_id) && [a.title,a.content,projectName(a.project_id),a.start_at,a.end_at].some(includes)).sort((a,b)=>(b.start_at||"").localeCompare(a.start_at||"")).slice(0,8);
  const markRows = marks.filter(m => !isArchivedProject(m.project_id) && [m.title,m.content,projectName(m.project_id),m.marked_at].some(includes)).sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||"")).slice(0,6);
  const group = (title,rows,render) => rows.length ? `<section class="search-group"><div class="search-group-title">${title}</div>${rows.map(render).join("")}</section>` : "";
  const result = (type,id,symbol,title,meta,kind="") => `<button class="search-result" data-search-type="${type}" data-search-id="${escapeHtml(id)}"><span class="search-result-symbol ${kind}">${symbol}</span><span class="search-result-copy"><strong>${escapeHtml(title)}</strong><small>${escapeHtml(meta)}</small></span><span class="search-result-arrow">↗</span></button>`;
  const html = group("项目",projectRows,p=>result("project",p.id,escapeHtml(p.symbol||"◈"),p.name,p.description||"项目"))
    + group("活动记录",activityRows,a=>result("activity",a.id,"◷",a.title,`${projectName(a.project_id)} · ${a.start_at ? dateText(a.start_at).replace(/星期./,"") : "时间未记录"}`,"activity"))
    + group("重要节点",markRows.filter(m=>{const p=projectById(m.project_id);return p&&!p.archived_at;}),m=>result("mark",m.id,"◇",m.title,`${projectName(m.project_id)} · ${m.marked_at||"日期未记录"}`,"mark"));
  container.innerHTML = html || '<p class="search-empty">没有找到匹配的记录。</p>';
}
function openSearchResult(type,id) {
  $("#search-dialog").close();
  if (type === "project") { if (!projectById(id)) return; selectedProjectId=id; showPage("project-detail"); }
  else if (type === "activity") openActivity(id,currentPage);
  else if (type === "mark") openMark(id,currentPage);
}
$("#search-open").addEventListener("click",openGlobalSearch);
$("#global-search-input").addEventListener("input",event=>renderSearchResults(event.target.value));
$("#search-dialog").addEventListener("click",event=>{ if(event.target===$("#search-dialog")) $("#search-dialog").close(); });
$("#search-dialog").addEventListener("keydown",event=>{
  if(event.key==="Enter"&&!event.isComposing){const first=$("#search-results .search-result");if(first){event.preventDefault();first.click();}}
});
document.addEventListener("keydown",event=>{
  if((event.ctrlKey||event.metaKey)&&event.key.toLowerCase()==="k"){event.preventDefault();openGlobalSearch();}
});

function renderToday() {
  $("#selected-date-title").textContent = "时间轴";
  $("#selected-date-subtitle").textContent = "几孤风月，屡变星霜。";
  $("#calendar-current").textContent = parseLocalDate(selectedDate).toLocaleDateString("zh-CN", {year:"numeric",month:"long",day:"numeric"});
  renderCalendar();
  $("#day-timeline").innerHTML = '<div class="empty-day"><strong>正在读取活动记录…</strong></div>';
  loadTimelineForDate(selectedDate);
}

async function loadTimelineForDate(date) {
  const requestSequence = ++timelineRequestSequence;
  try {
    const [rows, projectRows, tagRows] = await Promise.all([
      window.LifeFlowApi.listActivitiesForDate(date),
      window.LifeFlowApi.listProjects(),
      window.LifeFlowApi.listTimelineTagsForDate(date)
    ]);
    if (requestSequence !== timelineRequestSequence || date !== selectedDate) return;
    timelineActivities = rows;
    backendActivityIds=new Set([...backendActivityIds,...rows.map(activity=>activity.id)]);
    timelineProjects = projectRows.map(withProjectAppearance);
    timelineTags = tagRows;
    backendProjectIds = new Set(projectRows.map(project=>project.id));
    renderTimelineActivities();
  } catch (error) {
    if (requestSequence !== timelineRequestSequence || date !== selectedDate) return;
    console.error("读取时间轴失败：", error);
    $("#day-timeline").innerHTML = `<div class="empty-day"><div class="empty-mark">⌁</div><strong>暂时无法连接后端</strong><p>${escapeHtml(error.message || "请确认 LifeFlow API 已启动。")}</p><p>活动记录现在由后端数据库提供，请检查 API 服务和数据库连接。</p></div>`;
  }
}

function renderTimelineActivities() {
  const dayStartMinutes = 5 * 60;
  const rows = timelineActivities
    .filter(activity => activity.start_at && localDateString(new Date(activity.start_at)) === selectedDate)
    .map(activity => ({activity, date:new Date(activity.start_at)}))
    .filter(row => !Number.isNaN(row.date.getTime()))
    .filter(row => {
      const minute = row.date.getHours() * 60 + row.date.getMinutes();
      return minute >= dayStartMinutes && minute < 24 * 60;
    })
    .sort((a,b) => a.date - b.date);

  const ticks = Array.from({length:39}, (_, index) => {
    const minutes = dayStartMinutes + index * 30;
    const major = index % 4 === 0 || index === 38;
    const label = major ? `${String(Math.floor(minutes / 60)).padStart(2,"0")}:00` : "";
    const kind = major ? "major" : index % 2 === 0 ? "hour" : "half";
    return `<div class="day-axis-tick ${kind}" data-minute="${minutes}">${label ? `<span>${label}</span>` : ""}</div>`;
  }).join("");

  const events = rows.map(({activity}) => {
    const project = projectById(activity.project_id);
    const date = new Date(activity.start_at);
    const minutes = date.getHours() * 60 + date.getMinutes();
    const duration = activity.end_at ? formatDuration((new Date(activity.end_at) - date) / 60000) : "";
    const activityPalette = [
      ["#F0EAFB","#B9A8DD"], ["#E5F5F4","#91C9C4"],
      ["#FBEAEC","#D9A2AD"], ["#EAF1FB","#A8BDDF"],
      ["#F2ECF8","#C2ADD8"], ["#EAF4E9","#A8C5A5"],
      ["#F9F1E4","#D7BC91"], ["#E8F3F8","#9FC5D8"]
    ];
    let colorHash = 0;
    for (const char of String(activity.id)) colorHash = (colorHash * 31 + char.charCodeAt(0)) >>> 0;
    const [activityBg, activityAccent] = activityPalette[colorHash % activityPalette.length];
    return `<article class="day-event activity-clickable" style="--activity-bg:${activityBg};--activity-accent:${activityAccent}" data-activity="${activity.id}" data-minute="${minutes}" tabindex="0" role="button">
      <div class="event-body">
        <div class="event-heading-line">
          <div class="event-time-inline">${timeText(activity.start_at)}${activity.end_at ? ` – ${timeText(activity.end_at)}` : ""}</div>
          <div class="event-title-row"><h3>${escapeHtml(activity.title)}</h3><span class="event-chevron">↗</span></div>
        </div>
        ${activity.content ? `<p>${escapeHtml(activity.content)}</p>` : ""}
        <div class="event-meta"><span class="project-dot" style="background:${activityAccent}"></span><span>${escapeHtml(projectName(activity.project_id))}</span>${duration ? `<span class="meta-separator">·</span><span>${duration}</span>` : ""}
        </div>
      </div>
    </article>`;
  }).join("");


  const stickyTags = timelineTags
    .filter(tag => tag.tagged_at && localDateString(new Date(tag.tagged_at)) === selectedDate)
    .map(tag => ({tag, date:new Date(tag.tagged_at)}))
    .filter(row => !Number.isNaN(row.date.getTime()))
    .filter(row => row.date.getHours()*60+row.date.getMinutes() >= dayStartMinutes)
    .map(({tag,date}) => {
      const minutes=date.getHours()*60+date.getMinutes();
      return `<button type="button" class="timeline-sticky-tag" data-timeline-tag="${escapeHtml(tag.id)}" data-minute="${minutes}" aria-label="便签：${escapeHtml(tag.title)}"><span class="timeline-sticky-pin"></span><span class="timeline-sticky-time">${timeText(tag.tagged_at)}</span><span class="timeline-sticky-label">${escapeHtml(tag.title)}</span></button>`;
    }).join("");

  $("#day-timeline").innerHTML = `<div class="day-timeline-canvas">
    <div class="day-axis" aria-label="每日时间刻度，从05:00到24:00">${ticks}<div class="day-axis-line"></div></div>
    <div class="day-events">${events || stickyTags ? `${stickyTags}${events}` : `<div class="empty-day"><div class="empty-mark">◷</div><strong>这一天还没有活动记录</strong><p>发生了什么，可以慢慢补充进来。</p><button class="text-button" data-action="new-activity">记录一段活动</button></div>`}</div>
  </div>`;
  const timelineCanvas = $("#day-timeline .day-timeline-canvas");
  requestAnimationFrame(() => layoutDayTimeline(timelineCanvas));
}
function layoutDayTimeline(canvas) {
  if (!canvas) return;

  const start = 5 * 60;
  const end = 24 * 60;
  const pixelsPerHour = 64;
  const gap = 12;
  const itemGap = 5;
  const tagHeight = 24;
  const baseY = minute => (minute - start) / 60 * pixelsPerHour;
  const groupsByMinute = new Map();

  const addToGroup = (minute, item) => {
    if (!groupsByMinute.has(minute)) groupsByMinute.set(minute, {minute, items:[]});
    groupsByMinute.get(minute).items.push(item);
  };

  canvas.querySelectorAll(".day-event").forEach(event => {
    event.style.height = "auto";
    event.style.top = "0px";
    addToGroup(Number(event.dataset.minute), {element:event, type:"activity"});
  });
  canvas.querySelectorAll(".timeline-sticky-tag").forEach(tag => {
    tag.style.top = "0px";
    addToGroup(Number(tag.dataset.minute), {element:tag, type:"tag"});
  });

  const groups = [...groupsByMinute.values()].sort((a,b) => a.minute-b.minute);
  let previousBottom = 0;

  groups.forEach(group => {
    const groupTop = Math.max(baseY(group.minute), previousBottom ? previousBottom + gap : 0);
    let cursor = groupTop;

    // Items at the same minute share a time anchor, but occupy separate
    // vertical space so a tag can never cover an activity card (or another tag).
    group.items.sort((a,b) => (a.type === "tag" ? 0 : 1) - (b.type === "tag" ? 0 : 1));
    group.items.forEach(item => {
      if (item.type === "tag") {
        item.element.style.top = `${cursor}px`;
        item.element.style.height = `${tagHeight}px`;
        cursor += tagHeight + itemGap;
        return;
      }

      const body = item.element.querySelector(".event-body");
      const cardHeight = body ? Math.ceil(body.getBoundingClientRect().height) : 0;
      item.element.style.top = `${cursor}px`;
      item.element.style.height = `${cardHeight}px`;
      cursor += cardHeight + itemGap;
    });

    previousBottom = cursor - itemGap;
  });

  const anchors = [{minute:start,y:0}];
  groups.forEach(group => {
    const firstItem = group.items[0]?.element;
    anchors.push({
      minute:group.minute,
      y:firstItem ? Number.parseFloat(firstItem.style.top) || 0 : baseY(group.minute)
    });
  });
  anchors.push({
    minute:end,
    y:Math.max(baseY(end), previousBottom + (groups.length ? gap : 0))
  });

  const yForMinute = minute => {
    const rightIndex = anchors.findIndex(anchor => anchor.minute >= minute);
    if (rightIndex < 0) return anchors[anchors.length - 1].y;
    if (rightIndex === 0) return anchors[0].y;
    const left = anchors[rightIndex - 1];
    const right = anchors[rightIndex];
    const ratio = (minute - left.minute) / (right.minute - left.minute);
    return left.y + (right.y - left.y) * ratio;
  };

  canvas.querySelectorAll(".day-axis-tick").forEach(tick => {
    tick.style.top = `${yForMinute(Number(tick.dataset.minute))}px`;
  });
  canvas.style.height = `${yForMinute(end)}px`;

  // Watch actual activity-card height changes (text wrapping and font loading).
  if (canvas._timelineResizeObserver) canvas._timelineResizeObserver.disconnect();
  if (typeof ResizeObserver !== "undefined") {
    let frame = 0;
    canvas._timelineResizeObserver = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => layoutDayTimeline(canvas));
    });
    canvas.querySelectorAll(".event-body").forEach(body => {
      canvas._timelineResizeObserver.observe(body);
    });
  }
}
// Recalculate after text wrapping changes card height (for example on resize).
if (!window.__lifeFlowTimelineResizeBound) {
  window.__lifeFlowTimelineResizeBound = true;
  let timelineLayoutFrame = 0;
  window.addEventListener("resize", () => {
    const canvas = $("#day-timeline .day-timeline-canvas");
    if (!canvas) return;
    cancelAnimationFrame(timelineLayoutFrame);
    timelineLayoutFrame = requestAnimationFrame(() => layoutDayTimeline(canvas));
  });
}
function renderCalendar() {
  const [year, month] = calendarMonth.split("-").map(Number);
  const firstDay = new Date(year, month - 1, 1).getDay();
  const daysInMonth = new Date(year, month, 0).getDate();
  $("#calendar-month-label").textContent = `${year}年${month}月`;
  const cells = [];
  for (let i = 0; i < firstDay; i++) cells.push('<span class="calendar-blank"></span>');
  for (let day = 1; day <= daysInMonth; day++) {
    const value = `${year}-${String(month).padStart(2,"0")}-${String(day).padStart(2,"0")}`;
    const classes = ["calendar-day", value === selectedDate ? "selected" : "", value === today() ? "is-today" : ""].filter(Boolean).join(" ");
    cells.push(`<button class="${classes}" data-calendar-date="${value}">${day}</button>`);
  }
  $("#calendar-days").innerHTML = cells.join("");
}
function formatDuration(minutes) {
  if (!Number.isFinite(minutes) || minutes <= 0) return "";
  const total = Math.round(minutes);
  const hours = Math.floor(total / 60);
  const rest = total % 60;
  return hours ? `${hours} 小时${rest ? ` ${rest} 分钟` : ""}` : `${rest} 分钟`;
}
function renderManagement() {
  // Management is a view of projects that have a real management identity.
  // A missing ID is a data-integrity issue; never expose a broken entry here.
  const activeProjects = projects.filter(project => !project.archived_at && project.management_id);
  const container = $("#management-project-list");
  if (!container) return;
  if (!activeProjects.length) {
    container.innerHTML = '<p class="management-project-empty">还没有可管理的进行中项目。</p>';
    return;
  }
  container.innerHTML = activeProjects.map(project => {
    const count = activities.filter(activity => activity.project_id === project.id).length;
    const latest = activities
      .filter(activity => activity.project_id === project.id)
      .sort((a,b) => (b.start_at || "").localeCompare(a.start_at || ""))[0];
    return `<button class="management-project-item" data-management-project="${escapeHtml(project.id)}">
      <span class="management-project-symbol symbol-${escapeHtml(project.tone || "green")}">${escapeHtml(project.symbol || "◈")}</span>
      <span class="management-project-copy">
        <strong>${escapeHtml(project.name)}</strong>
        <small>${escapeHtml(project.description || "尚未补充项目描述")}</small>
        <span class="management-project-meta">${count} 段活动${latest?.start_at ? ` · 最近记录于 ${dateText(latest.start_at).replace(/星期./,"")}` : ""}</span>
      </span>
      <span class="management-project-arrow">↗</span>
    </button>`;
  }).join("");
}
function managementStorageKey(projectId, date) {
  return `lifeflow-management:${projectId}:${date}`;
}

function managementSelectedDateKey(projectId) {
  return `lifeflow-management-selected-date:${projectId}`;
}
function readManagementSelectedDate(projectId) {
  try {
    const date = localStorage.getItem(managementSelectedDateKey(projectId)) || "";
    return /^\d{4}-\d{2}-\d{2}$/.test(date) ? date : "";
  } catch (error) {
    console.warn("读取项目管理选中日期失败：", error);
    return "";
  }
}
function writeManagementSelectedDate(projectId, date) {
  if (!projectId || !/^\d{4}-\d{2}-\d{2}$/.test(date)) return;
  try { localStorage.setItem(managementSelectedDateKey(projectId), date); }
  catch (error) { console.warn("保存项目管理选中日期失败：", error); }
}
function readManagementDay(projectId, date) {
  const fallback = { projectId, date, note: "", entries: [], summary: "", pendingSync: false, remoteUpdatedAt: null, conflict: false };
  try {
    const saved = JSON.parse(localStorage.getItem(managementStorageKey(projectId, date)) || "null");
    if (!saved || typeof saved !== "object") return fallback;
    return { ...fallback, note: typeof saved.note === "string" ? saved.note : "",
      entries: Array.isArray(saved.entries) ? saved.entries.filter(x => typeof x === "string") : [],
      summary: typeof saved.summary === "string" ? saved.summary : "",
      pendingSync: saved.pendingSync === true,
      remoteUpdatedAt: typeof saved.remoteUpdatedAt === "string" ? saved.remoteUpdatedAt : null,
      conflict: saved.conflict === true };
  } catch (error) { console.warn("读取项目管理内容失败：", error); return fallback; }
}
function managementDayHasContent(day) {
  return Boolean(day && (
    String(day.note || "").trim() ||
    String(day.summary || "").trim() ||
    (Array.isArray(day.entries) && day.entries.some(entry => String(entry || "").trim()))
  ));
}
function managementRecordHasContent(record) {
  return Boolean(record && (
    String(record.note || "").trim() ||
    String(record.summary || "").trim() ||
    (Array.isArray(record.elements) && record.elements.some(entry => String(entry || "").trim()))
  ));
}
let managementSaveQueues = new Map();
let managementConflictDraft = null;
let managementProjectStatusVerified = true;
function setManagementReadOnly(readOnly, message = "") {
  const controls = [$("#management-note"), $("#management-summary"), $("#management-entry-input"), ...all("#management-entry-form button"), ...all("#management-entry-list [data-remove-management-entry]")];
  controls.filter(Boolean).forEach(control => { control.disabled = readOnly; });
  const hint = $("#management-sync-hint");
  if (readOnly && hint) hint.querySelectorAll("[data-management-conflict], [data-management-retry]").forEach(button => button.remove());
  if (hint && message) hint.textContent = message;
  if (!readOnly && hint && hint.textContent.startsWith("项目状态暂时无法验证")) hint.textContent = "";
}
let managementCalendarDates = new Set();
let managementCalendarRequestSequence = 0;
let managementDayLoadSequence = 0;
let managementSaveDebounceTimer = null;
function cacheManagementDayDraft() {
  if (!managementDayState.projectId || !managementDayState.date) return;
  const snapshot = {
    ...managementDayState,
    entries: [...managementDayState.entries],
    pendingSync: true
  };
  try {
    localStorage.setItem(
      managementStorageKey(snapshot.projectId, snapshot.date),
      JSON.stringify(snapshot)
    );
  } catch (error) {
    console.warn("即时缓存项目管理草稿失败：", error);
  }
}
function scheduleManagementDaySave(delay = 400) {
  if (managementSaveDebounceTimer) clearTimeout(managementSaveDebounceTimer);
  managementSaveDebounceTimer = setTimeout(() => {
    managementSaveDebounceTimer = null;
    saveManagementDay();
  }, delay);
}

async function saveManagementDay() {
  // A direct save (date/project navigation, entry changes, conflict resolution)
  // supersedes any pending keystroke debounce.
  if (managementSaveDebounceTimer) {
    clearTimeout(managementSaveDebounceTimer);
    managementSaveDebounceTimer = null;
  }
  if (!managementDayState.projectId || !managementDayState.date) return;
  const recordProject = projectById(managementDayState.projectId);
  if (recordProject?.archived_at) return;
  if (currentPage === "management-project-detail" &&
      selectedManagementProjectId === managementDayState.projectId &&
      backendProjectIds.has(managementDayState.projectId) &&
      !managementProjectStatusVerified) {
    managementDayState.pendingSync = true;
    try { localStorage.setItem(managementStorageKey(managementDayState.projectId, managementDayState.date), JSON.stringify(managementDayState)); }
    catch (error) { console.warn("缓存只读状态下的管理草稿失败：", error); }
    return;
  }
  const snapshot = {...managementDayState, entries:[...managementDayState.entries], pendingSync: true};
  const key = managementStorageKey(snapshot.projectId, snapshot.date);
  const hasConflict = managementDayState.conflict ||
    (managementConflictDraft?.projectId === snapshot.projectId && managementConflictDraft?.date === snapshot.date);
  managementDayState.pendingSync = true;
  if (hasConflict) {
    // Continue capturing edits locally while a conflict is unresolved, but
    // never send them until the user explicitly chooses a conflict resolution.
    snapshot.conflict = true;
    managementDayState.conflict = true;
    managementConflictDraft = snapshot;
    try { localStorage.setItem(key, JSON.stringify(snapshot)); }
    catch (error) { console.warn("缓存冲突中的项目管理内容失败：", error); }
    return;
  }
  try { localStorage.setItem(key, JSON.stringify(snapshot)); }
  catch (error) { console.warn("缓存项目管理内容失败：", error); }
  const project = projectById(snapshot.projectId);
  if (!project?.management_id || !backendProjectIds.has(project.id)) return;
  const hint = document.querySelector("#management-sync-hint");
  if (hint && selectedManagementProjectId === snapshot.projectId && managementDayState.date === snapshot.date) hint.textContent = "正在同步…";
  const previous = managementSaveQueues.get(key) || Promise.resolve();
  const pending = previous.catch(() => {}).then(async () => {
    if (managementConflictDraft?.projectId === snapshot.projectId && managementConflictDraft?.date === snapshot.date) return;
    // Earlier saves in this same per-day queue may have advanced the server version.
    // Read the latest cached token at execution time, not when the user typed.
    const latest = readManagementDay(snapshot.projectId, snapshot.date);
    const requestSnapshot = {...snapshot, remoteUpdatedAt: latest.remoteUpdatedAt || snapshot.remoteUpdatedAt || null};
    const saved = await window.LifeFlowApi.saveManagementDay(project.management_id, project.id, snapshot.date, requestSnapshot);
    const cached = readManagementDay(snapshot.projectId, snapshot.date);
    cached.remoteUpdatedAt = saved.updated_at || cached.remoteUpdatedAt || null;
    const sameContent = cached.note === snapshot.note && cached.summary === snapshot.summary &&
      cached.entries.length === snapshot.entries.length && cached.entries.every((entry, index) => entry === snapshot.entries[index]);
    if (sameContent) cached.pendingSync = false;
    try { localStorage.setItem(key, JSON.stringify(cached)); } catch (error) { console.warn("更新项目管理同步状态失败：", error); }
    if (managementDayState.projectId === snapshot.projectId && managementDayState.date === snapshot.date) {
      managementDayState.remoteUpdatedAt = cached.remoteUpdatedAt;
      if (sameContent) managementDayState.pendingSync = false;
    }
    if (selectedManagementProjectId === snapshot.projectId) {
      if (managementDayHasContent(snapshot)) managementCalendarDates.add(snapshot.date);
      else managementCalendarDates.delete(snapshot.date);
      renderManagementCalendar();
    }
  });
  managementSaveQueues.set(key, pending);
  try {
    await pending;
    const hint = document.querySelector("#management-sync-hint");
    if (managementSaveQueues.get(key) === pending && hint && selectedManagementProjectId === snapshot.projectId && managementDayState.date === snapshot.date) hint.textContent = "";
  } catch (error) {
    console.error("项目管理记录同步失败：", error);
    const hint = document.querySelector("#management-sync-hint");
    if (managementSaveQueues.get(key) === pending && hint && selectedManagementProjectId === snapshot.projectId && managementDayState.date === snapshot.date) {
      if (error?.status === 409) {
        managementConflictDraft = {...readManagementDay(snapshot.projectId, snapshot.date), entries:[...snapshot.entries]};
        managementConflictDraft.note = snapshot.note;
        managementConflictDraft.summary = snapshot.summary;
        managementConflictDraft.pendingSync = true;
        managementConflictDraft.conflict = true;
        try { localStorage.setItem(key, JSON.stringify(managementConflictDraft)); } catch (storageError) { console.warn("保存冲突草稿失败：", storageError); }
        managementDayState = {...managementConflictDraft, entries:[...managementConflictDraft.entries]};
        hint.textContent = "这一天已在其他设备上更新。你的本地草稿已保留，请选择采用服务器版本，或明确用本地草稿覆盖。";
        renderManagementConflictActions();
      } else {
        hint.textContent = "同步失败，内容已暂存在本地。网络恢复后可以手动重试。";
        const retry = document.createElement("button");
        retry.type = "button";
        retry.className = "management-conflict-action";
        retry.dataset.managementRetry = "true";
        retry.textContent = "重新同步";
        hint.append(document.createTextNode(" "), retry);
      }
    }
  } finally {
    if (managementSaveQueues.get(key) === pending) managementSaveQueues.delete(key);
  }
}
function renderManagementConflictActions() {
  const hint = document.querySelector("#management-sync-hint");
  if (!hint || !managementConflictDraft) return;
  hint.querySelectorAll("[data-management-conflict]").forEach(button => button.remove());
  const serverButton = document.createElement("button");
  serverButton.type = "button";
  serverButton.className = "management-conflict-action";
  serverButton.dataset.managementConflict = "server";
  serverButton.textContent = "采用服务器版本";
  const localButton = document.createElement("button");
  localButton.type = "button";
  localButton.className = "management-conflict-action";
  localButton.dataset.managementConflict = "local";
  localButton.textContent = "保留本地并覆盖";
  hint.append(document.createTextNode(" "), serverButton, localButton);
}
document.querySelector("#management-sync-hint").addEventListener("click", async event => {
  const retryButton = event.target.closest("[data-management-retry]");
  if (retryButton) {
    retryButton.disabled = true;
    await saveManagementDay();
    return;
  }
  const button = event.target.closest("[data-management-conflict]");
  if (!button || !managementConflictDraft) return;
  const draft = {...managementConflictDraft, entries:[...managementConflictDraft.entries]};
  const project = projectById(draft.projectId);
  if (!project?.management_id || !backendProjectIds.has(project.id)) return;
  const hint = document.querySelector("#management-sync-hint");
  hint.querySelectorAll("[data-management-conflict]").forEach(item => { item.disabled = true; });
  try {
    const remote = await window.LifeFlowApi.getManagementDay(project.management_id, project.id, draft.date);
    if (button.dataset.managementConflict === "server") {
      managementDayState = remote
        ? {projectId:project.id,date:draft.date,note:remote.note||"",entries:Array.isArray(remote.elements)?remote.elements:[],summary:remote.summary||"",pendingSync:false,remoteUpdatedAt:remote.updated_at||null}
        : {projectId:project.id,date:draft.date,note:"",entries:[],summary:"",pendingSync:false,remoteUpdatedAt:null};
      managementConflictDraft = null;
      managementDayState.conflict = false;
      localStorage.setItem(managementStorageKey(project.id,draft.date),JSON.stringify(managementDayState));
      if (selectedManagementProjectId === project.id && managementDayState.date === draft.date) {
        $("#management-note").value = managementDayState.note;
        $("#management-summary").value = managementDayState.summary;
        renderManagementEntries();
      }
      hint.textContent = "已采用服务器版本。";
      renderManagementCalendar();
      return;
    }
    // Rebase only after an explicit user choice; never silently overwrite.
    draft.remoteUpdatedAt = remote?.updated_at || null;
    draft.pendingSync = true;
    draft.conflict = false;
    managementConflictDraft = null;
    managementDayState = draft;
    localStorage.setItem(managementStorageKey(project.id,draft.date),JSON.stringify(draft));
    if (selectedManagementProjectId === project.id && managementDayState.date === draft.date) {
      $("#management-note").value = draft.note;
      $("#management-summary").value = draft.summary;
      renderManagementEntries();
    }
    hint.textContent = "正在用本地草稿覆盖服务器版本…";
    await saveManagementDay();
  } catch (error) {
    console.error("处理项目管理记录冲突失败：",error);
    hint.textContent = "处理冲突失败，本地草稿仍然保留。请检查网络后重试。";
    renderManagementConflictActions();
  }
});

let managementCalendarMonth = today().slice(0, 7);

let managementProjectSwitchSequence = 0;
async function openManagementProject(projectId) {
  const project = projectById(projectId);
  if (!project) return;

  const switchSequence = ++managementProjectSwitchSequence;
  const previousProjectId = selectedManagementProjectId;
  if (currentPage === "management-project-detail" &&
      managementDayState.projectId === previousProjectId &&
      managementDayState.date) {
    // Read the live controls before leaving the current project. Input events
    // normally keep these values in state; this also protects against a very
    // fast navigation immediately after the last keystroke.
    const note = $("#management-note")?.value ?? managementDayState.note;
    const summary = $("#management-summary")?.value ?? managementDayState.summary;
    const changed = note !== managementDayState.note || summary !== managementDayState.summary;
    if (changed) {
      managementDayState.note = note;
      managementDayState.summary = summary;
    }
    if (changed || managementSaveDebounceTimer || (managementDayState.pendingSync && !managementDayState.conflict)) await saveManagementDay();
    const key = managementStorageKey(managementDayState.projectId, managementDayState.date);
    const queued = managementSaveQueues.get(key);
    if (queued) await queued.catch(() => {});
  }

  if (switchSequence !== managementProjectSwitchSequence) return;
  selectedManagementProjectId = project.id;
  const date = managementDayState.projectId === project.id && managementDayState.date
    ? managementDayState.date
    : (readManagementSelectedDate(project.id) || today());
  managementDayState = readManagementDay(project.id, date);
  writeManagementSelectedDate(project.id, date);
  persistPageState();
  showPage("management-project-detail");
}
async function renderManagementProjectDetail() {
  const loadSequence = ++managementDayLoadSequence;
  const project = projectById(selectedManagementProjectId);
  if (!project) {
    managementDayLoadSequence++;
    selectedManagementProjectId = null;
    showPage("management");
    return;
  }

  const archived = Boolean(project.archived_at);
  managementProjectStatusVerified = !archived && !backendProjectIds.has(project.id);
  setManagementReadOnly(archived || !managementProjectStatusVerified,
    archived ? "该项目已归档，项目管理记录仅供查看。" : "");

  // Active projects must be verified before editing. An archived project is
  // intentionally kept on this page and is only allowed to read its history.
  if (backendProjectIds.has(project.id) && !archived) {
    try {
      const freshProject = await window.LifeFlowApi.getProject(project.id);
      if (loadSequence !== managementDayLoadSequence || selectedManagementProjectId !== project.id) return;
      if (!freshProject) throw new Error("项目不存在");
      Object.assign(project, freshProject);
      if (freshProject.archived_at) {
        managementProjectStatusVerified = false;
        setManagementReadOnly(true, "该项目已归档，项目管理记录仅供查看。");
      } else if (!freshProject.management_id) {
        managementProjectStatusVerified = false;
        setManagementReadOnly(true, "这个项目尚未建立管理页面关联，当前内容仅显示本地缓存，暂时不能编辑或同步。请先修复项目的 management_id。");
      } else {
        managementProjectStatusVerified = true;
        setManagementReadOnly(false);
      }
    } catch (error) {
      console.warn("刷新项目管理状态失败，管理页进入只读模式：", error);
      managementProjectStatusVerified = false;
      setManagementReadOnly(true, "项目状态暂时无法验证。当前显示本地缓存，已暂停编辑和同步；联网后重新打开即可恢复。");
    }
  }

  const isArchived = Boolean(project.archived_at);
  if (isArchived) {
    managementProjectStatusVerified = false;
    setManagementReadOnly(true, "该项目已归档，项目管理记录仅供查看。");
  }
  const date = managementDayState.projectId === project.id && managementDayState.date
    ? managementDayState.date
    : (readManagementSelectedDate(project.id) || today());
  managementDayState = readManagementDay(project.id, date);
  managementConflictDraft = managementDayState.conflict ? {...managementDayState, entries:[...managementDayState.entries]} : null;
  writeManagementSelectedDate(project.id, date);
  $("#management-detail-project-name").textContent = project.name;
  $("#management-date-label").textContent = new Date(`${date}T00:00:00`).toLocaleDateString("zh-CN",{year:"numeric",month:"long",day:"numeric",weekday:"long"});
  const syncHint = document.querySelector("#management-sync-hint");
  if (syncHint) syncHint.textContent = isArchived
    ? "该项目已归档 · 档案室只读"
    : managementDayState.conflict ? "这一天存在尚未处理的编辑冲突。你的本地草稿已保留。" : "";
  if (project.management_id && backendProjectIds.has(project.id)) {
    try {
      const remote = await window.LifeFlowApi.getManagementDay(project.management_id, project.id, date);
      if (loadSequence !== managementDayLoadSequence || selectedManagementProjectId !== project.id || managementDayState.date !== date) return;
      if (isArchived) {
        // The archived view is a historical reader: server records are
        // authoritative and local unsynced drafts must never be replayed.
        managementDayState = remote
          ? {projectId:project.id,date,note:remote.note||"",entries:Array.isArray(remote.elements)?remote.elements:[],summary:remote.summary||"",pendingSync:false,remoteUpdatedAt:remote.updated_at||null}
          : {projectId:project.id,date,note:"",entries:[],summary:"",pendingSync:false,remoteUpdatedAt:null};
        managementConflictDraft = null;
        localStorage.setItem(managementStorageKey(project.id,date),JSON.stringify(managementDayState));
      } else if (managementDayState.conflict) {
        managementConflictDraft = {...managementDayState, entries:[...managementDayState.entries]};
        if (syncHint) renderManagementConflictActions();
      } else if (managementDayState.pendingSync) {
        await saveManagementDay();
      } else if (remote) {
        managementDayState = {projectId:project.id,date,note:remote.note||"",entries:Array.isArray(remote.elements)?remote.elements:[],summary:remote.summary||"",pendingSync:false,remoteUpdatedAt:remote.updated_at||null};
        localStorage.setItem(managementStorageKey(project.id,date),JSON.stringify(managementDayState));
      } else if (managementDayHasContent(managementDayState)) {
        managementDayState.pendingSync = true;
        await saveManagementDay();
      }
    } catch(error) {
      console.error("读取项目管理记录失败：",error);
      if (loadSequence === managementDayLoadSequence && syncHint && selectedManagementProjectId === project.id && managementDayState.date === date) {
        syncHint.textContent = isArchived ? "历史记录读取失败，当前显示本地缓存内容。" : "读取失败，当前显示本地缓存内容。";
      }
    }
  }
  managementCalendarMonth = date.slice(0, 7);
  await loadManagementCalendarDates(project);
  if (loadSequence !== managementDayLoadSequence || selectedManagementProjectId !== project.id || managementDayState.date !== date) return;
  $("#management-note").value = managementDayState.note;
  $("#management-summary").value = managementDayState.summary;
  renderManagementEntries();
  renderManagementCalendar();
}
$("#management-detail-project-name").addEventListener("click", () => {
  if (!selectedManagementProjectId) return;
  selectedProjectId = selectedManagementProjectId;
  projectDetailReturnPage = "management-project-detail";
  showPage("project-detail");
});
async function selectManagementDate(date) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return;
  const loadSequence = ++managementDayLoadSequence;
  await saveManagementDay();
  if (loadSequence !== managementDayLoadSequence) return;
  const projectId = selectedManagementProjectId;
  const project = projectById(projectId);
  managementDayState = readManagementDay(projectId, date);
  managementConflictDraft = managementDayState.conflict ? {...managementDayState, entries:[...managementDayState.entries]} : null;
  writeManagementSelectedDate(projectId, date);
  persistPageState();
  if (history.state?.lifeflowPage) history.replaceState(capturePageState(), "", location.href);
  if (project?.management_id && backendProjectIds.has(projectId)) {
    try {
      const remote = await window.LifeFlowApi.getManagementDay(project.management_id,projectId,date);
      if (loadSequence !== managementDayLoadSequence || selectedManagementProjectId !== projectId || managementDayState.date !== date) return;
      if (project.archived_at) {
        managementDayState = remote
          ? {projectId,date,note:remote.note||"",entries:Array.isArray(remote.elements)?remote.elements:[],summary:remote.summary||"",pendingSync:false,remoteUpdatedAt:remote.updated_at||null}
          : {projectId,date,note:"",entries:[],summary:"",pendingSync:false,remoteUpdatedAt:null};
        managementConflictDraft = null;
        localStorage.setItem(managementStorageKey(projectId,date),JSON.stringify(managementDayState));
      } else if (managementDayState.conflict) {
        managementConflictDraft = {...managementDayState, entries:[...managementDayState.entries]};
        const conflictHint = document.querySelector("#management-sync-hint");
        if (conflictHint) { conflictHint.textContent = "这一天存在尚未处理的编辑冲突。你的本地草稿已保留。"; renderManagementConflictActions(); }
      } else if (managementDayState.pendingSync) {
        await saveManagementDay();
      } else if (remote) {
        managementDayState = {projectId,date,note:remote.note||"",entries:Array.isArray(remote.elements)?remote.elements:[],summary:remote.summary||"",pendingSync:false,remoteUpdatedAt:remote.updated_at||null};
        localStorage.setItem(managementStorageKey(projectId,date),JSON.stringify(managementDayState));
      } else if (managementDayHasContent(managementDayState)) {
        managementDayState.pendingSync = true;
        await saveManagementDay();
      }
    } catch(error) {
      console.error("读取项目管理记录失败：",error);
      const hint = document.querySelector("#management-sync-hint");
      if (loadSequence === managementDayLoadSequence && hint && selectedManagementProjectId === projectId && managementDayState.date === date) hint.textContent = "读取失败，当前显示本地缓存内容。";
    }
  }
  const hint = document.querySelector("#management-sync-hint");
  if (hint && selectedManagementProjectId === projectId && managementDayState.date === date && !hint.textContent.startsWith("读取失败") && !managementDayState.conflict) hint.textContent = "";
  managementCalendarMonth = date.slice(0, 7);
  $("#management-date-label").textContent = new Date(`${date}T00:00:00`).toLocaleDateString("zh-CN",{year:"numeric",month:"long",day:"numeric",weekday:"long"});
  $("#management-note").value = managementDayState.note;
  $("#management-summary").value = managementDayState.summary;
  renderManagementEntries();
  renderManagementCalendar();
  $("#management-date-calendar").hidden = true;
}
function managementDatesWithContent(projectId) {
  const prefix = `lifeflow-management:${projectId}:`, dates = new Set(managementCalendarDates);
  try {
    for (let i=0;i<localStorage.length;i++) {
      const key=localStorage.key(i);
      if (!key || !key.startsWith(prefix)) continue;
      const value=JSON.parse(localStorage.getItem(key)||"null");
      if (managementDayHasContent(value)) dates.add(key.slice(prefix.length));
    }
  } catch(error) { console.warn("读取日历日期失败：",error); }
  return dates;
}
async function loadManagementCalendarDates(project) {
  const sequence = ++managementCalendarRequestSequence;
  managementCalendarDates = new Set();
  if (!project?.management_id || !backendProjectIds.has(project.id)) {
    if (project && backendProjectIds.has(project.id) && !project.management_id) {
      setManagementReadOnly(true, "项目管理关联异常：缺少 management_id，日历历史暂时无法读取。请先修复项目关联。");
    }
    renderManagementCalendar();
    return;
  }
  try {
    const records = await window.LifeFlowApi.listManagementDays(project.management_id, project.id);
    if (sequence !== managementCalendarRequestSequence || selectedManagementProjectId !== project.id) return;
    managementCalendarDates = new Set(records
      .filter(managementRecordHasContent)
      .map(record => record.record_date)
      .filter(date => /^\d{4}-\d{2}-\d{2}$/.test(date)));
    renderManagementCalendar();
  } catch (error) {
    if (sequence === managementCalendarRequestSequence && selectedManagementProjectId === project.id) {
      console.error("读取项目管理历史日期失败：", error);
      const hint = document.querySelector("#management-sync-hint");
      if (hint) hint.textContent = "日历历史读取失败，当前标记可能不完整。请检查网络后重新打开项目管理页。";
    }
  }
}
function renderManagementCalendar() {
  const title=$("#management-calendar-month"), days=$("#management-calendar-days");
  if (!title || !days || !selectedManagementProjectId) return;
  const [year,month]=managementCalendarMonth.split("-").map(Number);
  title.textContent=new Date(year,month-1,1).toLocaleDateString("zh-CN",{year:"numeric",month:"long"});
  const offset=new Date(year,month-1,1).getDay(), count=new Date(year,month,0).getDate();
  const content=managementDatesWithContent(selectedManagementProjectId), selected=managementDayState.date, cells=[];
  for(let i=0;i<offset;i++) cells.push('<span class="management-calendar-blank" aria-hidden="true"></span>');
  for(let day=1;day<=count;day++){
    const date=`${year}-${String(month).padStart(2,"0")}-${String(day).padStart(2,"0")}`;
    const has=content.has(date);
    cells.push(`<button type="button" class="management-calendar-day${date===selected?" is-selected":""}${date===today()?" is-today":""}${has?" has-content":""}" data-management-date="${date}" aria-label="${date}${has?"，有内容":""}" aria-pressed="${date===selected}">${day}<i aria-hidden="true"></i></button>`);
  }
  days.innerHTML=cells.join("");
}
function renderManagementEntries() {
  const container = $("#management-entry-list");
  if (!container) return;
  container.innerHTML = managementDayState.entries.length
    ? managementDayState.entries.map((entry, index) => `<div class="management-entry"><span aria-hidden="true">*</span><span>${escapeHtml(entry)}</span><button type="button" data-remove-management-entry="${index}" aria-label="删除条目" ${managementProjectStatusVerified ? "" : "disabled"}>×</button></div>`).join("")
    : '<p class="management-entry-empty">还没有条目。</p>';
}
function addManagementEntry(value) {
  if (!managementProjectStatusVerified) return;
  const entry = value.trim().replace(/^\*\s*/, "");
  if (!entry) return;
  managementDayState.entries.push(entry);
  saveManagementDay();
  renderManagementEntries();
}
function renderProjects() {
  const activeProjects = projects.filter(project => !project.archived_at);
  $("#all-projects").innerHTML = activeProjects.length ? activeProjects.map(project => {
    const count = activities.filter(a => a.project_id === project.id).length;
    const latest = activities.filter(a => a.project_id === project.id).sort((a,b) => (b.start_at || "").localeCompare(a.start_at || ""))[0];
    return `<button class="project-card" data-project="${project.id}" draggable="true">
      <span class="project-symbol symbol-${project.tone}">${escapeHtml(project.symbol)}</span>
      <span class="project-card-main"><strong>${escapeHtml(project.name)}</strong><small>${escapeHtml(project.description || "尚未补充项目描述")}</small>
      <span class="project-card-meta">${count} 段活动${latest?.start_at ? ` · 最近记录于 ${dateText(latest.start_at).replace(/星期./,"")}` : ""}</span></span><span class="project-card-tags" aria-label="项目标签">${(project.tags||[]).map(id=>tags.find(tag=>tag.id===id)).filter(Boolean).map(tag=>`<span class="tag-chip">${escapeHtml(tag.name)}</span>`).join("")}</span>
    </button>`;
  }).join("") : '<p class="empty-state">还没有项目。</p>';
}
async function loadProjectsFromApi() {
  const sequence=++projectListRequestSequence,container=$("#all-projects");
  if(!projects.length)container.innerHTML='<p class="empty-state">正在读取项目…</p>';
  try{
    const [rows,tagRows]=await Promise.all([
      window.LifeFlowApi.listProjects(true),
      window.LifeFlowApi.listTags()
    ]);
    if(sequence!==projectListRequestSequence)return;
    tags=tagRows;
    const previous=new Map(projects.map(project=>[project.id,project]));
    backendProjectIds=new Set(rows.map(project=>project.id));
    projects.splice(0,projects.length,...rows.map(row=>{
      const old=previous.get(row.id)||{};
      return {...withProjectAppearance(row),tags:row.tags||[],
        outline_versions:old.outline_versions||[{version:1,content:row.outline||"",created_at:row.created_at}],
        current_outline_version:old.current_outline_version||1,selected_outline_version:old.selected_outline_version||1};
    }));
    renderProjects();
    if(currentPage==="management")renderManagement();
    if(currentPage==="archive")renderArchive();
    if(currentPage==="review"||currentPage==="marks")renderReview();
    if(currentPage==="project-detail" && selectedProjectId) {
      if(projectById(selectedProjectId)) {
        renderProjectDetail();
        loadProjectDetailFromApi(selectedProjectId);
      } else {
        showPage("projects");
      }
    }
  }catch(error){
    if(sequence!==projectListRequestSequence)return;
    console.error("读取项目失败：",error);
    const message=`<div class="empty-state"><strong>暂时无法读取项目</strong><p>${escapeHtml(error.message||"请确认 API 服务已启动。")}</p><button type="button" class="secondary-button" data-retry-projects>重新连接</button></div>`;
    if (container) container.innerHTML=message;
    if (currentPage === "management") {
      const managementContainer=$("#management-project-list");
      if (managementContainer) managementContainer.innerHTML=message;
    }
  }
}
async function loadProjectDetailFromApi(projectId){
  if(!projectId||!backendProjectIds.has(projectId))return;
  const sequence=++projectDetailRequestSequence;
  try{
    const [project,rows,projectMarks,outlineRows]=await Promise.all([
      window.LifeFlowApi.getProject(projectId),
      window.LifeFlowApi.listActivitiesForProject(projectId),
      window.LifeFlowApi.listMarksForProject(projectId),
      window.LifeFlowApi.listProjectOutlineVersions(projectId)
    ]);
    if(sequence!==projectDetailRequestSequence||selectedProjectId!==projectId)return;
    const old=projectById(projectId)||{};
    const outlineVersions=outlineRows.map(row=>({version:row.version,content:row.content,created_at:row.created_at,updated_at:row.updated_at}));
    const currentVersion=outlineVersions.reduce((max,row)=>Math.max(max,row.version),1);
    const mapped={...withProjectAppearance(project),tags:project.tags||[],
      outline_versions:outlineVersions,
      current_outline_version:currentVersion,
      selected_outline_version:Math.min(old.selected_outline_version||currentVersion,currentVersion)};
    const index=projects.findIndex(item=>item.id===projectId);
    if(index>=0)projects.splice(index,1,mapped);else projects.push(mapped);
    activities=activities.filter(item=>item.project_id!==projectId).concat(rows);
    backendActivityIds=new Set([...backendActivityIds,...rows.map(activity=>activity.id)]);
    marks=marks.filter(item=>item.project_id!==projectId).concat(projectMarks);
    renderProjectDetail();
  }catch(error){
    if(sequence!==projectDetailRequestSequence||selectedProjectId!==projectId)return;
    console.error("读取项目详情失败：",error);
    $("#project-detail-content").innerHTML=`<div class="empty-state"><strong>暂时无法读取项目详情</strong><p>${escapeHtml(error.message||"请确认 API 服务已启动。")}</p><button type="button" class="secondary-button" data-retry-project-detail>重新连接</button></div>`;
  }
}

let draggedProjectId = null;
$("#all-projects").addEventListener("dragstart", event => {
  const card=event.target.closest(".project-card");
  if(!card)return;
  draggedProjectId=card.dataset.project;
  card.classList.add("is-dragging");
  event.dataTransfer.effectAllowed="move";
  event.dataTransfer.setData("text/plain",draggedProjectId);
});
$("#all-projects").addEventListener("dragover", event => {
  const card=event.target.closest(".project-card");
  if(!card||!draggedProjectId||card.dataset.project===draggedProjectId)return;
  event.preventDefault();
  event.dataTransfer.dropEffect="move";
  const rect=card.getBoundingClientRect();
  const after=(event.clientY-rect.top)>rect.height/2;
  card.classList.toggle("drop-before",!after);
  card.classList.toggle("drop-after",after);
});
$("#all-projects").addEventListener("dragleave", event => {
  const card=event.target.closest(".project-card");
  if(card&&!card.contains(event.relatedTarget))card.classList.remove("drop-before","drop-after");
});
$("#all-projects").addEventListener("drop", event => {
  const card=event.target.closest(".project-card");
  if(!card||!draggedProjectId)return;
  event.preventDefault();
  const from=projects.findIndex(p=>p.id===draggedProjectId);
  const to=projects.findIndex(p=>p.id===card.dataset.project);
  if(from<0||to<0||from===to)return;
  const previous=projects.slice();
  const [moved]=projects.splice(from,1);
  const targetIndex=projects.findIndex(p=>p.id===card.dataset.project);
  const rect=card.getBoundingClientRect();
  const insertAfter=(event.clientY-rect.top)>rect.height/2;
  projects.splice(targetIndex+(insertAfter?1:0),0,moved);
  renderProjects();
  window.LifeFlowApi.reorderProjects(projects.filter(project=>!project.archived_at).map(project=>project.id))
    .catch(error=>{projects.splice(0,projects.length,...previous);renderProjects();alert(error.message||"项目排序保存失败");});
});
$("#all-projects").addEventListener("dragend", () => {
  draggedProjectId=null;
  all("#all-projects .project-card").forEach(card=>card.classList.remove("is-dragging","drop-before","drop-after"));
});
function renderProjectCalendar(rows) {
  const [year, month] = projectCalendarMonth.split("-").map(Number);
  const firstDay = new Date(year, month - 1, 1);
  const offset = (firstDay.getDay() + 6) % 7;
  const daysInMonth = new Date(year, month, 0).getDate();
  const dailyMilliseconds = new Map();
  const datesWithRecords = new Set();

  // rows are loaded from listActivitiesForProject(), so calendar totals use
  // the latest project activities returned by the backend.
  rows.forEach(activity => {
    if (!activity.start_at) return;
    const start = new Date(activity.start_at);
    if (Number.isNaN(start.getTime())) return;
    const date = localDateString(start);
    datesWithRecords.add(date);
    if (!activity.end_at) return;
    const end = new Date(activity.end_at);
    const duration = end.getTime() - start.getTime();
    if (!Number.isFinite(duration) || duration <= 0) return;
    dailyMilliseconds.set(date, (dailyMilliseconds.get(date) || 0) + duration);
  });
  const dailyMinutes = new Map([...dailyMilliseconds].map(([date, milliseconds]) => [date, Math.round(milliseconds / 60000)]));
  const cells = [];
  for (let i = 0; i < offset; i++) cells.push('<span class="project-calendar-blank" aria-hidden="true"></span>');
  for (let day = 1; day <= daysInMonth; day++) {
    const date = projectCalendarMonth + "-" + String(day).padStart(2, "0");
    const hasRecords = datesWithRecords.has(date);
    const selected = date === projectCalendarSelectedDate;
    const total = dailyMinutes.get(date) || 0;
    const duration = Math.floor(total / 60) + "h" + String(total % 60).padStart(2, "0") + "min";
    cells.push('<button type="button" class="project-calendar-day' + (hasRecords ? ' has-records' : '') + (selected ? ' is-selected' : '') + '" data-project-calendar-date="' + date + '" aria-pressed="' + selected + '" aria-label="' + date + (hasRecords ? ', 有活动记录，当日总时长' + duration : '') + '"><span class="project-calendar-day-number">' + day + '</span>' + (hasRecords ? '<span class="project-calendar-day-duration">' + duration + '</span>' : '') + '</button>');
  }
  return cells.join("");
}
function ensureProjectOutlineVersions(project){if(!Array.isArray(project.outline_versions)||!project.outline_versions.length){project.outline_versions=[{version:1,content:project.outline||"",created_at:new Date().toISOString()}];project.current_outline_version=1;}if(!project.current_outline_version)project.current_outline_version=Math.max(...project.outline_versions.map(v=>Number(v.version)||1));const current=project.outline_versions.find(v=>v.version===project.current_outline_version);if(current)project.outline=current.content;return project.outline_versions.slice().sort((a,b)=>b.version-a.version);}
function selectedOutlineVersion(project){const versions=ensureProjectOutlineVersions(project);return versions.find(v=>v.version===project.current_outline_version)||versions[0];}
function renderProjectDetail(){
 const project=projectById(selectedProjectId);if(!project){
  const content=$("#project-detail-content");
  if(content)content.innerHTML='<div class="empty-state"><strong>正在读取项目…</strong><p>请稍候。</p></div>';
  return;
 }
 const archived=Boolean(project.archived_at);
 const managementLink=$("#project-management-link");
 if(managementLink)managementLink.hidden=!project.management_id;
 const backButton=$("#page-project-detail .detail-back-row .back-button");
 if(backButton){const returnPage=archived?"archive":projectDetailReturnPage;backButton.textContent=archived?"← 返回归档":returnPage==="management-project-detail"?"← 返回项目管理":"← 所有项目";backButton.dataset.page=returnPage;}
 const versions=ensureProjectOutlineVersions(project),currentVersion=selectedOutlineVersion(project),displayedVersion=versions.find(v=>v.version===project.selected_outline_version)||currentVersion,isCurrent=displayedVersion.version===currentVersion.version;
 const rows=activities.filter(a=>a.project_id===project.id).sort((a,b)=>(b.start_at||"").localeCompare(a.start_at||""));
 const datedRows=rows.filter(a=>a.start_at&&/^\d{4}-\d{2}-\d{2}/.test(a.start_at));
 if(projectCalendarProjectId!==project.id){projectCalendarProjectId=project.id;const latestDate=datedRows[0]?.start_at.slice(0,10)||today();projectCalendarSelectedDate=latestDate;projectCalendarMonth=latestDate.slice(0,7);}
 const selectedDayRows=datedRows.filter(a=>a.start_at.slice(0,10)===projectCalendarSelectedDate).sort((a,b)=>(a.start_at||"").localeCompare(b.start_at||"")),undatedRows=rows.filter(a=>!a.start_at),projectMarks=marks.filter(m=>m.project_id===project.id).sort((a,b)=>(b.marked_at||"").localeCompare(a.marked_at||""));
 const outlineText=displayedVersion.content||"这条脉络还没有补充内容。",outlineLines=outlineText.split("\n").length;
 if(projectTrajectoryProjectId!==project.id){projectTrajectoryProjectId=project.id;projectTrajectorySelectedDate=null;}
 const trajectoryByDate=new Map();
 datedRows.forEach(activity=>{const date=activity.start_at.slice(0,10);if(!trajectoryByDate.has(date))trajectoryByDate.set(date,{date,activities:[],marks:[]});trajectoryByDate.get(date).activities.push(activity);});
 projectMarks.filter(mark=>mark.marked_at&&/^\\d{4}-\\d{2}-\\d{2}/.test(mark.marked_at)).forEach(mark=>{const date=mark.marked_at.slice(0,10);if(!trajectoryByDate.has(date))trajectoryByDate.set(date,{date,activities:[],marks:[]});trajectoryByDate.get(date).marks.push(mark);});
 const trajectoryDays=[...trajectoryByDate.values()].sort((a,b)=>a.date.localeCompare(b.date));
 if(projectTrajectorySelectedDate&&!trajectoryByDate.has(projectTrajectorySelectedDate))projectTrajectorySelectedDate=null;
 const firstTrajectoryDate=trajectoryDays[0]?.date,lastTrajectoryDate=trajectoryDays[trajectoryDays.length-1]?.date;
 const trajectorySpanDays=firstTrajectoryDate&&lastTrajectoryDate?Math.max(1,(new Date(lastTrajectoryDate+"T12:00:00")-new Date(firstTrajectoryDate+"T12:00:00"))/86400000):1;
 const trajectoryWidth=Math.max(720,Math.min(2400,Math.ceil(trajectorySpanDays/30)*42+100));
 const trajectoryNodes=trajectoryDays.map(day=>{
  const x=trajectoryDays.length===1?50:((new Date(day.date+"T12:00:00")-new Date(firstTrajectoryDate+"T12:00:00"))/(trajectorySpanDays*86400000))*100;
  const total=day.activities.length+day.marks.length,size=Math.min(25,10+Math.max(0,total-1)*2+(day.marks.length?4:0));
  const brightness=Math.min(1,.48+total*.12+(day.marks.length?.22:0));
  const selected=projectTrajectorySelectedDate===day.date;
  const activityCount=day.activities.length,markCount=day.marks.length;
  const previewTitle=day.marks[0]?.title||day.activities[0]?.title||"记录";
  const previewMeta=[activityCount?`${activityCount} 条活动`:"",markCount?`${markCount} 个重要节点`:""].filter(Boolean).join(" · ");
  return `<button type="button" class="project-trajectory-node ${markCount?"has-mark":""} ${selected?"is-selected":""}" style="--node-x:${x.toFixed(3)}%;--node-size:${size}px;--node-brightness:${brightness.toFixed(2)};--node-count:${total}" data-trajectory-date="${day.date}" data-tooltip-title="${escapeHtml(previewTitle)}${(activityCount+markCount)>1?` 等 ${activityCount+markCount} 项`:""}" data-tooltip-meta="${previewMeta}" aria-label="${day.date}，${activityCount} 条活动，${markCount} 个重要节点" aria-pressed="${selected}"><span class="project-trajectory-node-core"><i></i></span></button>`;
 }).join("");
 const selectedTrajectoryDay=trajectoryDays.find(day=>day.date===projectTrajectorySelectedDate);
 const trajectoryDetails=selectedTrajectoryDay?`<div class="project-trajectory-details"><div class="project-trajectory-details-heading"><strong>${selectedTrajectoryDay.date.replace(/^(\\d{4})-(\\d{2})-(\\d{2})$/,"$1年$2月$3日")}</strong><button type="button" class="project-trajectory-close" data-trajectory-close aria-label="收起详情">×</button></div><div class="project-trajectory-detail-items">${selectedTrajectoryDay.activities.map(activity=>`<button type="button" class="project-trajectory-detail-item" data-activity="${escapeHtml(activity.id)}"><i class="trajectory-activity-dot"></i><span><strong>${escapeHtml(activity.title)}</strong><small>活动记录 · ${timeText(activity.start_at)}</small></span><b>↗</b></button>`).join("")}${selectedTrajectoryDay.marks.map(mark=>`<button type="button" class="project-trajectory-detail-item is-mark" data-mark="${escapeHtml(mark.id)}"><i class="trajectory-mark-diamond"></i><span><strong>${escapeHtml(mark.title)}</strong><small>重要节点</small></span><b>↗</b></button>`).join("")}</div></div>`:"";
 const trajectoryHtml=trajectoryDays.length?`<section class="project-trajectory-section"><div class="project-trajectory-rail"><div class="project-trajectory-origin"><span class="project-trajectory-origin-symbol">${escapeHtml(project.symbol||"◈")}</span><span><strong>${escapeHtml(project.name)}</strong><small>${firstTrajectoryDate} — ${lastTrajectoryDate}</small></span></div><div class="project-trajectory-scroll"><div class="project-trajectory-track" style="width:${trajectoryWidth}px"><i class="project-trajectory-line"></i>${trajectoryNodes}</div></div></div>${trajectoryDetails}</section>`:"";
 $("#project-detail-content").innerHTML=`
 <div class="detail-heading"><div class="project-heading-editable"><div class="project-title-row"><h1 ${archived?"":`data-inline-edit="project" data-id="${project.id}" data-field="name"`}>${escapeHtml(project.name)}</h1><div class="project-detail-tags">${(project.tags||[]).map(id=>tags.find(t=>t.id===id)).filter(Boolean).map(t=>`<button type="button" class="tag-chip project-detail-tag-button" ${archived?"":`data-edit="project" data-id="${project.id}"`} aria-label="项目标签：${escapeHtml(t.name)}">${escapeHtml(t.name)}</button>`).join("")||`<button type="button" class="tag-chip project-detail-tag-button project-detail-tag-empty" ${archived?"":`data-edit="project" data-id="${project.id}"`}>${archived?"无标签":"添加标签"}</button>`}</div></div><p class="subheading" ${archived?"":`data-inline-edit="project" data-id="${project.id}" data-field="description"`}>${escapeHtml(project.description||"尚未补充项目描述")}</p></div>${archived?`<span class="archive-readonly-label">档案室 · 只读</span>`:`<div class="detail-actions project-detail-actions"><div class="project-action-menu-wrap"><button type="button" class="primary-button project-action-menu-trigger" data-project-actions="${project.id}" aria-haspopup="true" aria-expanded="false">记录选项</button></div></div>`}</div>
 <section class="project-outline project-outline-editable"><div class="project-outline-heading"><h2>项目脉络</h2><div class="outline-version-controls"><label class="outline-version-picker"><select ${archived?"disabled":""} data-outline-version aria-label="选择项目脉络版本">${versions.map(v=>`<option value="${v.version}" ${v.version===displayedVersion.version?"selected":""}>v${v.version}${v.version===currentVersion.version?" · 当前":""}</option>`).join("")}</select><span aria-hidden="true">▾</span></label>${archived?"":`<button type="button" class="secondary-button outline-create-version" data-create-outline-version>创建新版本</button>`}</div></div><button type="button" class="project-outline-preview markdown-content ${outlineLines>5?"is-collapsed":""}" ${archived?"":`data-open-outline`}>${renderMarkdown(outlineText)}</button><div class="project-outline-footer"><span>v${displayedVersion.version}${isCurrent?" · 当前版本":" · 历史存档"}</span></div></section>
 <div class="project-detail-columns"><section class="detail-section project-activity-section"><div class="section-heading"><h2>活动记录</h2></div><div class="project-calendar"><div class="project-calendar-header"><button type="button" data-project-calendar-prev aria-label="上个月">‹</button><button type="button" data-project-calendar-next aria-label="下个月">›</button><input class="project-calendar-date-picker" type="date" value="${projectCalendarSelectedDate}" aria-label="选择日期"></div><div class="project-calendar-weekdays"><span>一</span><span>二</span><span>三</span><span>四</span><span>五</span><span>六</span><span>日</span></div><div class="project-calendar-grid">${renderProjectCalendar(rows)}</div></div><div class="project-calendar-records"><div class="project-calendar-selected-date"><span>${projectCalendarSelectedDate.replace(/^(\d{4})-(\d{2})-(\d{2})$/,"$1年$2月$3日")}</span></div>${selectedDayRows.length?selectedDayRows.map(a=>`<button class="record-line" data-activity="${a.id}"><span class="record-line-date">${timeText(a.start_at)}${a.end_at?` – ${timeText(a.end_at)}`:""}</span><strong>${escapeHtml(a.title)}</strong><small>${escapeHtml(a.content||"")}</small></button>`).join(""):'<p class="empty-state">这一天还没有活动记录。</p>'}</div>${undatedRows.length?`<div class="project-calendar-undated"><span>未记录日期</span>${undatedRows.map(a=>`<button class="record-line" data-activity="${a.id}"><strong>${escapeHtml(a.title)}</strong></button>`).join("")}</div>`:""}</section><section class="detail-section"><div class="section-heading"><h2>重要节点</h2><span>${projectMarks.length}</span></div>${projectMarks.length?projectMarks.map(m=>`<button class="record-line mark-line" data-mark="${m.id}"><span class="record-line-date">${escapeHtml(m.marked_at||"日期未记录")}</span><strong>${escapeHtml(m.title)}</strong><small>查看节点 ↗</small></button>`).join(""):'<p class="empty-state">还没有主动标记的重要节点。</p>'}</section></div>${trajectoryHtml}`;
}
function renderMarkdown(source){
 const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;").replace(/'/g,"&#39;");
 const inl=s=>{let x=esc(s);x=x.replace(/`([^`]+)`/g,"<code>$1</code>").replace(/\*\*(.+?)\*\*/g,"<strong>$1</strong>").replace(/__(.+?)__/g,"<strong>$1</strong>").replace(/(^|[^*])\*([^*\n]+)\*/g,"$1<em>$2</em>").replace(/(^|[^_])_([^_\n]+)_/g,"$1<em>$2</em>").replace(/\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)/g,'<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>');return x;};
 const lines=String(source||"").replace(/\r/g,"").split("\n"),out=[];let p=[],list="",code=false,cb=[];
 const fp=()=>{if(p.length){out.push("<p>"+p.map(inl).join("<br>")+"</p>");p=[];}},fl=()=>{if(list){out.push("</"+list+">");list="";}};
 for(const line of lines){if(line.trim().startsWith("```")){fp();fl();if(code){out.push("<pre><code>"+esc(cb.join("\n"))+"</code></pre>");cb=[];code=false;}else code=true;continue;}if(code){cb.push(line);continue;}if(!line.trim()){fp();fl();continue;}
 const h=line.match(/^(#{1,6})\s+(.+)$/);if(h){fp();fl();let n=h[1].length;out.push("<h"+n+">"+inl(h[2])+"</h"+n+">");continue;}
 if(/^\s*(---|\*\*\*|___)\s*$/.test(line)){fp();fl();out.push("<hr>");continue;}
 const q=line.match(/^>\s?(.*)$/);if(q){fp();fl();out.push("<blockquote>"+inl(q[1])+"</blockquote>");continue;}
 const ul=line.match(/^\s*[-*+]\s+(.+)$/),ol=line.match(/^\s*\d+[.)]\s+(.+)$/);if(ul||ol){fp();let kind=ul?"ul":"ol";if(list!==kind){fl();out.push("<"+kind+">");list=kind;}out.push("<li>"+inl((ul||ol)[1])+"</li>");continue;}fl();p.push(line);
 }fp();fl();if(code)out.push("<pre><code>"+esc(cb.join("\n"))+"</code></pre>");return out.join("")||'<p>这条脉络还没有补充内容。</p>';
}
function openOutlineEditor(project,version,editable=true){editable=editable&&!project.archived_at;$("#outline-dialog-title").textContent=`项目脉络 · v${version.version}`;$("#outline-version-label").textContent=editable?"当前版本 · 可编辑":"历史版本 · 只读";$("#outline-content").value=version.content||"";$("#outline-content").readOnly=!editable;$("#outline-save").hidden=!editable;$("#outline-toolbar").hidden=!editable;$("#outline-live-preview").hidden=true;$("#outline-content").hidden=false;$("#outline-preview-toggle").textContent="预览";$("#outline-dialog").dataset.projectId=project.id;$("#outline-dialog").dataset.version=String(version.version);$("#outline-dialog").showModal();}
function openActivity(id, fromPage = currentPage) {
  if (!activityById(id)) return;
  selectedActivityId = id;
  activityReturnPage = fromPage;
  showPage("activity-detail");
}
function renderActivityDetail() {
  const activity = activityById(selectedActivityId);
  if (!activity) return;
  const archived=isArchivedProject(activity.project_id);
  const apiBacked=backendProjectIds.has(activity.project_id) || timelineActivities.some(row=>row.id===activity.id);
  const readOnly=archived;
  $("#activity-detail-content").innerHTML = `
    <div class="detail-heading"><div><p class="eyebrow">ACTIVITY</p><h1 ${readOnly?"":`data-inline-edit="activity" data-id="${activity.id}" data-field="title"`}>${escapeHtml(activity.title)}</h1><p class="subheading">${escapeHtml(projectName(activity.project_id))}${archived?" · 已归档":""}</p></div>${readOnly?`<span class="archive-readonly-label">档案室 · 只读</span>`:`<div class="detail-actions"><button class="icon-action danger" data-delete-direct="activity" data-id="${activity.id}" aria-label="删除活动" title="移入回收站"><svg class="trash-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M4 7h16M10 11v6m4-6v6M5 7l1 13h12l1-13M9 7V4h6v3"/></svg></button></div>`}</div>
    <div class="activity-detail-meta">
      <div><span>日期</span>${readOnly?`<strong>${dateText(activity.start_at)}</strong>`:`<button type="button" class="activity-time-value" data-time-open="start_at">${dateText(activity.start_at)}</button>`}</div>
      <div><span>开始</span>${readOnly?`<strong>${timeText(activity.start_at)}</strong>`:`<button type="button" class="activity-time-value" data-time-open="start_at">${timeText(activity.start_at)}</button>`}</div>
      <div><span>结束</span>${readOnly?`<strong>${timeText(activity.end_at)}</strong>`:`<button type="button" class="activity-time-value" data-time-open="end_at">${timeText(activity.end_at)}</button>`}</div>
      ${readOnly?"":`<div class="activity-time-editor" id="activity-time-editor" hidden><div class="activity-time-editor-fields"><label>日期<input id="activity-time-date" type="date"></label><label>时间<input id="activity-time-clock" type="time" step="60"></label></div><div class="activity-time-editor-actions"><button type="button" class="secondary-button" data-time-cancel>取消</button><button type="button" class="primary-button" data-time-save>保存</button></div></div>`}
    </div>
    <section class="project-outline"><h2>活动内容</h2><p ${readOnly?"":`data-inline-edit="activity" data-id="${activity.id}" data-field="content"`}>${escapeHtml(activity.content || "这段活动还没有补充内容。")}</p></section>
    <section class="project-outline activity-note-section"><h2>Note</h2><p ${readOnly?"":`data-inline-edit="activity" data-id="${activity.id}" data-field="note"`}>${escapeHtml(activity.note || "还没有添加 Note。")}</p></section>
    ${apiBacked?"":`<section class="project-outline reflection-section"><div class="editable-section-heading"><h2>我的心得</h2></div><p ${archived?"":`data-inline-edit="activity" data-id="${activity.id}" data-field="reflection"`}>${escapeHtml(activity.reflection || "这段经历有什么收获、疑问或新的想法？可以留在这里。")}</p></section>`}
`;
  $("#activity-back").textContent = activityReturnPage === "project-detail" ? "← 返回项目" : activityReturnPage === "today" ? "← 返回当天" : "← 返回";
}
function renderMarks() {
  const rows = marks.filter(mark => { const project=projectById(mark.project_id); return project && !project.archived_at; }).slice().sort((a,b) => (b.marked_at || "").localeCompare(a.marked_at || ""));
  const renderRow = mark => `
    <button class="mark-row" data-mark="${mark.id}"><span class="mark-symbol">◇</span><span class="mark-copy"><strong>${escapeHtml(mark.title)}</strong><small>${escapeHtml(projectName(mark.project_id))} · ${escapeHtml(mark.marked_at || "日期未记录")}</small>${mark.content ? `<span>${escapeHtml(mark.content)}</span>` : ""}</span><span class="card-chevron">↗</span></button>`;
  const container = $("#all-marks");
  container.classList.toggle("marks-by-project", marksByProject);
  if (!rows.length) {
    container.innerHTML = '<p class="empty-state">还没有重要节点。</p>';
  } else if (marksByProject) {
    container.innerHTML = projects.map(project => {
      const projectMarks = rows.filter(mark => mark.project_id === project.id);
      if (!projectMarks.length) return "";
      return `<section class="mark-project-group"><div class="mark-project-heading"><span class="project-dot symbol-${escapeHtml(project.tone || "green")}"></span><h2>${escapeHtml(project.name)}</h2><span>${projectMarks.length} 个节点</span></div>${projectMarks.map(renderRow).join("")}</section>`;
    }).join("") + rows.filter(mark => !projectById(mark.project_id)).map(renderRow).join("");
  } else {
    container.innerHTML = rows.map(renderRow).join("");
  }
  const toggle = $("#marks-view-toggle");
  if (toggle) {
    toggle.innerHTML = `<span aria-hidden="true">${marksByProject ? "☷" : "▦"}</span>`;
    toggle.setAttribute("aria-label", marksByProject ? "切换为按时间排列" : "切换为按项目分类");
    toggle.title = marksByProject ? "按时间排列" : "按项目分类";
    toggle.setAttribute("aria-pressed", String(marksByProject));
  }
}
function openMark(id, fromPage = currentPage) {
  selectedMarkId = id;
  markReturnPage = fromPage;
  showPage("mark-detail");
}
function renderMarkDetail() {
  const mark = marks.find(item => item.id === selectedMarkId);
  if (!mark) return;
  const archived=isArchivedProject(mark.project_id);
  const linkedActivity = activityById(mark.activity_id);
  $("#mark-detail-content").innerHTML = `
    <div class="detail-heading"><span class="mark-symbol large">◇</span><div><p class="eyebrow">MARK</p><h1 ${archived?"":`data-inline-edit="mark" data-id="${mark.id}" data-field="title"`}>${escapeHtml(mark.title)}</h1><p class="subheading">${escapeHtml(projectName(mark.project_id))} · ${escapeHtml(mark.marked_at || "日期未记录")}${archived?" · 已归档":""}</p></div>${archived?"":`<div class="detail-actions"><button class="icon-action danger" data-delete-direct="mark" data-id="${mark.id}" aria-label="删除重要节点" title="移入回收站"><svg class="trash-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="M4 7h16M10 11v6m4-6v6M5 7l1 13h12l1-13M9 7V4h6v3"/></svg></button></div>`}</div>
    <section class="project-outline"><div class="editable-section-heading"><h2>节点记录</h2></div><p ${archived?"":`data-inline-edit="mark" data-id="${mark.id}" data-field="content"`}>${escapeHtml(mark.content || "这个节点还没有补充内容。")}</p></section>
    ${linkedActivity ? `<section class="detail-section"><div class="section-heading"><h2>关联活动</h2></div><button class="record-line" data-activity="${linkedActivity.id}"><span class="record-line-date">${dateText(linkedActivity.start_at)}</span><strong>${escapeHtml(linkedActivity.title)}</strong><small>查看活动 ↗</small></button></section>` : ""}`;
  $("#mark-back").textContent = markReturnPage === "project-detail" ? "← 返回项目" : "← 重要节点";
}
let reviewCalendarYear = Number(today().slice(0,4));
let reviewSelectedDate = today();
let reviewWeekOffset = 0;

function getReviewWeekRange() {
  const now = parseLocalDate(today());
  const mondayOffset = (now.getDay() + 6) % 7;
  const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - mondayOffset + reviewWeekOffset * 7);
  const end = new Date(start.getFullYear(), start.getMonth(), start.getDate() + 7);
  return {start, end, startKey:localDateString(start), endKey:localDateString(new Date(end.getFullYear(),end.getMonth(),end.getDate()-1))};
}
function getActivityWeekMinutes(activity, start, end) {
  if (!activity.start_at || !activity.end_at) return 0;
  const activityStart = new Date(activity.start_at);
  const activityEnd = new Date(activity.end_at);
  if (!Number.isFinite(activityStart.getTime()) || !Number.isFinite(activityEnd.getTime()) || activityEnd <= activityStart) return 0;
  return Math.max(0, Math.min(activityEnd.getTime(), end.getTime()) - Math.max(activityStart.getTime(), start.getTime())) / 60000;
}
function getIsoWeekInfo(date) {
  const value=new Date(date.getFullYear(),date.getMonth(),date.getDate());
  value.setDate(value.getDate()+3-((value.getDay()+6)%7));
  const year=value.getFullYear();
  const firstThursday=new Date(year,0,4);
  firstThursday.setDate(firstThursday.getDate()+3-((firstThursday.getDay()+6)%7));
  const week=1+Math.round((value-firstThursday)/604800000);
  return {year,week};
}
function getIsoWeekMonday(year,week) {
  const jan4=new Date(year,0,4);
  const monday=new Date(year,0,4-((jan4.getDay()+6)%7));
  monday.setDate(monday.getDate()+(week-1)*7);
  return monday;
}
function renderReviewWeek() {
  const {start,end,startKey,endKey}=getReviewWeekRange();
  const isoWeek=getIsoWeekInfo(start);
  $("#review-week-label").textContent=`${isoWeek.year}年第${isoWeek.week}周`;
  $("#review-week-picker").value=`${isoWeek.year}-W${String(isoWeek.week).padStart(2,"0")}`;
  const totals=new Map();
  activities.forEach(activity=>{
    const minutes=getActivityWeekMinutes(activity,start,end);
    if(minutes<=0)return;
    const project=projectById(activity.project_id);
    const key=activity.project_id;
    totals.set(key,(totals.get(key)||0)+minutes);
  });
  const sorted=[...totals.entries()].sort((a,b)=>b[1]-a[1]);
  const totalMinutes=sorted.reduce((sum,row)=>sum+row[1],0);
  $("#review-week-total").textContent=formatDuration(totalMinutes)||"0 分钟";
  const piePalette=["#C6EAE5","#D7DDF4","#EAF6E8","#BBD4E7","#D9D5F0","#C4E7F2","#F3E5F5","#FBE9E7","#F4F6DF","#C6E2D4","#D4D9EB","#EEF5F0","#F0FBF8"];
  let pieOffset=0;
  const pieSegments=sorted.map(([projectId,minutes],index)=>{
    const percent=totalMinutes?minutes/totalMinutes*100:0;
    const segment={projectId,minutes,percent,color:piePalette[index%piePalette.length],start:pieOffset,end:pieOffset+percent};
    pieOffset+=percent;
    return segment;
  });
  const chartWidth=480;
  const chartHeight=Math.max(220,Math.ceil(Math.max(1,Math.ceil(pieSegments.length/2))*29+34));
  const cx=chartWidth/2,cy=chartHeight/2,radius=Math.min(76,(chartHeight-34)/2);
  let angle=-Math.PI/2;
  const chartSlices=pieSegments.map(segment=>{
    const sweep=segment.percent/100*Math.PI*2;
    const middle=angle+sweep/2;
    const x1=cx+radius*Math.cos(angle),y1=cy+radius*Math.sin(angle);
    const x2=cx+radius*Math.cos(angle+sweep),y2=cy+radius*Math.sin(angle+sweep);
    const large=sweep>Math.PI?1:0;
    const path=sweep>=Math.PI*2-.0001
      ?`<circle cx="${cx}" cy="${cy}" r="${radius}" fill="${segment.color}" stroke="rgba(255,255,255,.78)" stroke-width="1.2"/>`
      :`<path d="M ${cx} ${cy} L ${x1.toFixed(2)} ${y1.toFixed(2)} A ${radius} ${radius} 0 ${large} 1 ${x2.toFixed(2)} ${y2.toFixed(2)} Z" fill="${segment.color}" stroke="rgba(255,255,255,.78)" stroke-width="1.2"/>`;
    angle+=sweep;
    return {...segment,middle,path,x1:cx+(radius+3)*Math.cos(middle),y1:cy+(radius+3)*Math.sin(middle),x2:cx+(radius+15)*Math.cos(middle),y2:cy+(radius+15)*Math.sin(middle),side:Math.cos(middle)>=0?"right":"left"};
  });
  const labels=[];
  ["left","right"].forEach(side=>{
    const group=chartSlices.filter(item=>item.side===side).sort((a,b)=>a.y2-b.y2);
    const gap=27,top=17,bottom=chartHeight-17;
    group.forEach((item,index)=>{
      const y=Math.max(top+index*gap,Math.min(bottom-(group.length-1-index)*gap,item.y2));
      const endX=side==="right"?cx+radius+25:cx-radius-25;
      const textX=side==="right"?endX+5:endX-5;
      const anchor=side==="right"?"start":"end";
      const direction=side==="right"?1:-1;
      const curve=`M ${item.x1.toFixed(1)} ${item.y1.toFixed(1)} C ${(item.x2+direction*8).toFixed(1)} ${(item.y2).toFixed(1)}, ${(endX-direction*12).toFixed(1)} ${y.toFixed(1)}, ${endX} ${y.toFixed(1)}`;
      labels.push(`<path d="${curve}" fill="none" stroke="#BBD4E7" stroke-width="1" stroke-linecap="round" opacity=".58"/><text x="${textX}" y="${(y+4).toFixed(1)}" text-anchor="${anchor}" fill="currentColor" font-size="12" font-weight="600">${escapeHtml(projectName(item.projectId))} ${item.percent.toFixed(1)}%</text>`);
    });
  });
  const chartSvg=pieSegments.length
    ?`<svg viewBox="0 0 ${chartWidth} ${chartHeight}" role="img" aria-label="${escapeHtml(pieSegments.map(item=>`${projectName(item.projectId)} ${item.percent.toFixed(1)}%`).join("，"))}" xmlns="http://www.w3.org/2000/svg">${chartSlices.map(item=>item.path).join("")}${labels.join("")}</svg>`
    :'<div class="review-week-pie-empty">暂无计时记录</div>';
  $("#review-week-pie").innerHTML=chartSvg;
  $("#review-week-pie").setAttribute("aria-label",pieSegments.length?pieSegments.map(segment=>`${projectName(segment.projectId)} ${segment.percent.toFixed(1)}%`).join("，"):"本周暂无计时记录");
  $("#review-week-projects").innerHTML=sorted.length?sorted.map(([projectId,minutes],index)=>{
    const project=projectById(projectId);
    const percent=totalMinutes?minutes/totalMinutes*100:0;
    const color=piePalette[index%piePalette.length];
    return `<div class="review-week-project">
      <span class="review-week-project-top"><strong><i class="review-week-project-dot" style="background:${color}"></i>${escapeHtml(project?.name||"未知项目")}${project?.archived_at?" · 已归档":""}</strong><span>${formatDuration(minutes)}</span></span>
      <span class="review-week-bar"><i style="width:${percent.toFixed(2)}%;background:${color}"></i></span>
      <span class="review-week-project-bottom"><small>${percent.toFixed(1)}%</small></span>
    </div>`;
  }).join(""):'<div class="review-day-empty">这一周还没有可统计的计时记录。</div>';

}

async function loadReviewDataFromApi(){
  try{
    const [projectRows,activityRows,markRows]=await Promise.all([
      window.LifeFlowApi.listProjects(true),
      window.LifeFlowApi.listActivities(),
      window.LifeFlowApi.listMarks()
    ]);
    const metadata=new Map(projects.map(project=>[project.id,project]));
    const backendIds=new Set(projectRows.map(project=>project.id));
    const mergedProjects=projectRows.map(project=>{
      const old=metadata.get(project.id)||{};
      return {...withProjectAppearance({...old,...project}),tags:project.tags||[]};
    });
    // The API is authoritative for durable records. Keep only UI-only project
    // presentation metadata; never retain stale browser-side record copies.
    projects.splice(0,projects.length,...mergedProjects);
    activities=activityRows;
    marks=markRows;
    backendProjectIds=backendIds;
    backendActivityIds=new Set(activityRows.map(activity=>activity.id));
    if(currentPage==="review")renderReview();
    if(currentPage==="marks")renderMarks();
  }catch(error){
    console.error("读取回顾数据失败：",error);
  }
}

function renderReview() {
  const activeProjects = projects.filter(p => !p.archived_at);
  const activeProjectIds = new Set(activeProjects.map(p => p.id));
  const activeActivities = activities.filter(a => activeProjectIds.has(a.project_id));
  const activeMarks = marks.filter(m => activeProjectIds.has(m.project_id));
  const allActivities = activities;
  $("#review-stats").innerHTML = [
    ["项目", activeProjects.length],
    ["活动", activeActivities.length],
    ["重要节点", activeMarks.length]
  ].map(([label, value]) => `<article><span>${label}</span><strong>${value}</strong></article>`).join("");
  renderReviewCalendar();
  renderReviewSelectedDay();
  renderReviewWeek();
  const months = [];
  const now = parseLocalDate(today());
  for (let i = 5; i >= 0; i--) {
    const date = new Date(now.getFullYear(), now.getMonth() - i, 1);
    const key = `${date.getFullYear()}-${String(date.getMonth()+1).padStart(2,"0")}`;
    months.push({key, label:`${date.getMonth()+1}月`, count:allActivities.filter(a => a.start_at?.startsWith(key)).length});
  }
  const max = Math.max(1, ...months.map(m => m.count));
  $("#month-chart").innerHTML = months.map(m => `<div class="month-column"><span class="month-count">${m.count || ""}</span><div class="month-bar-track"><i style="height:${m.count ? Math.max(5, m.count/max*100) : 0}%"></i></div><small>${m.label}</small></div>`).join("");
  $("#project-review-list").innerHTML = projects.map(project => {
    const count = allActivities.filter(a => a.project_id === project.id).length;
    const width = allActivities.length ? count / allActivities.length * 100 : 0;
    return `<div class="project-review-row"><span>${escapeHtml(project.name)}</span><div><i style="width:${width}%"></i></div><small>${count}</small></div>`;
  }).join("");
}

function reviewActivityCounts(year) {
  const counts = new Map();
  activities.forEach(activity => {
    if (!activity.start_at) return;
    const start = new Date(activity.start_at);
    if (!Number.isFinite(start.getTime())) return;
    const date = localDateString(start);
    if (date.startsWith(String(year))) counts.set(date, (counts.get(date) || 0) + 1);
  });
  return counts;
}
function renderReviewCalendar() {
  const year = reviewCalendarYear;
  const counts = reviewActivityCounts(year);
  const first = new Date(year,0,1);
  const last = new Date(year,11,31);
  const start = new Date(year,0,1-first.getDay());
  const weeks = Math.ceil((Math.round((last-start)/86400000)+1)/7);
  const monthLabels = [];
  let previousMonth = -1;
  for (let week=0; week<weeks; week++) {
    const date = new Date(start.getFullYear(),start.getMonth(),start.getDate()+week*7);
    if(date.getFullYear()===year && date.getMonth()!==previousMonth){
      monthLabels.push(`<span style="grid-column:${week+1}">${date.getMonth()+1}月</span>`);
      previousMonth=date.getMonth();
    }
  }
  const cells=[];
  for(let week=0;week<weeks;week++){
    for(let weekday=0;weekday<7;weekday++){
      const date=new Date(start.getFullYear(),start.getMonth(),start.getDate()+week*7+weekday);
      const value=localDateString(date);
      if(date.getFullYear()!==year){cells.push('<span class="review-heat-cell is-outside" aria-hidden="true"></span>');continue;}
      const count=counts.get(value)||0;
      const level=count===0?0:count===1?1:count<=2?2:count<=4?3:4;
      const selected=value===reviewSelectedDate;
      cells.push(`<button type="button" class="review-heat-cell level-${level}${selected?" is-selected":""}${value===today()?" is-today":""}" data-review-date="${value}" aria-label="${value}，${count}段活动" aria-pressed="${selected}" title="${value} · ${count} 段活动"></button>`);
    }
  }
  $("#review-calendar-year").textContent=String(year);
  $("#review-calendar-months").innerHTML=monthLabels.join("");
  $("#review-calendar-grid").innerHTML=cells.join("");
}
function renderReviewSelectedDay() {
  const date=reviewSelectedDate;
  const dayStart=parseLocalDate(date);
  const dayStartMs=dayStart.getTime();
  const dayEndMs=new Date(dayStart.getFullYear(),dayStart.getMonth(),dayStart.getDate()+1).getTime();
  const now=Date.now();
  const dayActivities=activities.map(activity=>{
    if(!activity.start_at)return null;
    const startMs=new Date(activity.start_at).getTime();
    const endMs=activity.end_at?new Date(activity.end_at).getTime():(date===today()?now:startMs);
    if(!Number.isFinite(startMs)||!Number.isFinite(endMs)||endMs<=startMs)return null;
    const clippedStart=Math.max(startMs,dayStartMs);
    const clippedEnd=Math.min(endMs,dayEndMs);
    return clippedEnd>clippedStart?{activity,start:clippedStart,end:clippedEnd,minutes:(clippedEnd-clippedStart)/60000}:null;
  }).filter(Boolean).sort((a,b)=>a.start-b.start);

  $("#review-selected-date-label").textContent=dayStart.toLocaleDateString("zh-CN",{year:"numeric",month:"long",day:"numeric",weekday:"long"});
  $("#review-selected-date-picker").value=date;

  // The curve measures overall occupied time, merging overlaps across projects.
  const merged=[];
  dayActivities.forEach(({start,end})=>{
    const last=merged[merged.length-1];
    if(last&&start<=last[1])last[1]=Math.max(last[1],end);
    else merged.push([start,end]);
  });
  const slotMinutes=30,slotMs=slotMinutes*60000,totalSlots=48;
  const ratios=Array.from({length:totalSlots},(_,index)=>{
    const from=dayStartMs+index*slotMs,to=from+slotMs;
    const occupied=merged.reduce((sum,[start,end])=>sum+Math.max(0,Math.min(end,to)-Math.max(start,from)),0);
    return Math.min(100,occupied/slotMs*100);
  });
  const totalOccupiedMinutes=Math.round(merged.reduce((sum,[start,end])=>sum+end-start,0)/60000);
  const width=760,height=270,left=48,right=18,top=18,bottom=42;
  const plotWidth=width-left-right,plotHeight=height-top-bottom;
  const x=index=>left+(index/(totalSlots-1))*plotWidth;
  const y=value=>top+(1-value/100)*plotHeight;
  const points=ratios.map((value,index)=>[x(index),y(value)]);
  const linePath=points.map(([px,py],index)=>index===0?`M ${px.toFixed(2)} ${py.toFixed(2)}`:`L ${px.toFixed(2)} ${py.toFixed(2)}`).join(" ");
  const areaPath=`${linePath} L ${x(totalSlots-1).toFixed(2)} ${y(0).toFixed(2)} L ${x(0).toFixed(2)} ${y(0).toFixed(2)} Z`;
  const yGrid=[0,25,50,75,100].map(value=>{
    const py=y(value);
    return `<g><line x1="${left}" y1="${py}" x2="${width-right}" y2="${py}" class="review-curve-gridline"/><text x="${left-10}" y="${py+4}" text-anchor="end" class="review-curve-axis-label">${value}%</text></g>`;
  }).join("");
  const xLabels=[0,12,24,36,47].map((index,i)=>{
    const labels=["00:00","06:00","12:00","18:00","24:00"];
    return `<text x="${i===4?width-right:x(index)}" y="${height-12}" text-anchor="${i===0?"start":i===4?"end":"middle"}" class="review-curve-axis-label">${labels[i]}</text>`;
  }).join("");
  const dots=points.map(([px,py],index)=>`<circle cx="${px}" cy="${py}" r="2.4" class="review-curve-point"><title>${String(Math.floor(index/2)).padStart(2,"0")}:${index%2?"30":"00"} · ${ratios[index].toFixed(0)}%</title></circle>`).join("");

  // Daily project summary uses the same horizontal-bar treatment as the weekly breakdown.
  const projectTotals=new Map();
  dayActivities.forEach(({activity,minutes})=>{
    const key=activity.project_id||"__unassigned__";
    projectTotals.set(key,(projectTotals.get(key)||0)+minutes);
  });
  const sortedProjects=[...projectTotals.entries()].sort((a,b)=>b[1]-a[1]);
  const dailyProjectTotal=sortedProjects.reduce((sum,[,minutes])=>sum+minutes,0);
  const palette=["#C6EAE5","#D7DDF4","#EAF6E8","#BBD4E7","#D9D5F0","#C4E7F2","#F3E5F5","#FBE9E7","#F4F6DF","#C6E2D4","#D4D9EB","#EEF5F0","#F0FBF8"];
  const projectSummary=sortedProjects.length?sortedProjects.map(([projectId,minutes],index)=>{
    const project=projectId==="__unassigned__"?null:projectById(projectId);
    const color=palette[index%palette.length];
    const percent=dailyProjectTotal?minutes/dailyProjectTotal*100:0;
    const widthPercent=percent;
    return `<div class="review-day-project">
      <div class="review-day-project-top"><strong><i style="background:${color}"></i>${escapeHtml(project?.name||"未归属项目")}</strong><span>${formatDuration(Math.round(minutes))}</span></div>
      <div class="review-day-project-track"><i style="width:${widthPercent.toFixed(2)}%;background:${color}"></i></div>
      <div class="review-day-project-bottom"><small>${percent.toFixed(1)}% · 占当天项目记录时长</small></div>
    </div>`;
  }).join(""):'<div class="review-day-empty">这一天还没有项目活动记录。</div>';

  $("#review-day-timeline").innerHTML=`
    <div class="review-curve-summary"><strong>${formatDuration(totalOccupiedMinutes)}</strong><span>当天实际学习时长（重叠时段不重复计算）</span></div>
    ${dayActivities.length?`<svg class="review-curve-svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="一天中每半小时的学习时段占比曲线，纵轴为该半小时内有学习记录的时间比例">
      ${yGrid}<path d="${areaPath}" class="review-curve-area"/><path d="${linePath}" class="review-curve-line"/>${dots}${xLabels}
    </svg><div class="review-curve-caption">每个点代表一个半小时区间；100% 表示这半小时都有学习记录。</div>`:'<div class="review-day-empty">这一天还没有学习时段。</div>'}
    <section class="review-day-project-summary">
      <div class="review-day-project-heading"><strong>每日项目汇总</strong><span>按项目统计记录时长</span></div>
      <div class="review-day-projects">${projectSummary}</div>
    </section>`;
}

function beginInlineEdit(el,event){
 if(el.isContentEditable || isArchivedProject(el.dataset.id))return;
 const type=el.dataset.inlineEdit,id=el.dataset.id,field=el.dataset.field;
 const item=type==="project"?projectById(id):type==="activity"?activityById(id):marks.find(x=>x.id===id);
 if(!item || (type==="project" ? Boolean(item.archived_at) : isArchivedProject(item.project_id)))return;
 el.dataset.originalValue=String(item[field]||"");
 if(!item[field])el.textContent="";
 el.contentEditable="true";el.setAttribute("role","textbox");
 el.setAttribute("aria-multiline",["description","outline","content","note","reflection"].includes(field)?"true":"false");
 el.classList.add("is-inline-editing");el.focus();
 try{const range=document.caretRangeFromPoint?.(event.clientX,event.clientY);if(range){const selection=getSelection();selection.removeAllRanges();selection.addRange(range);}else{const range=document.createRange();range.selectNodeContents(el);range.collapse(false);const selection=getSelection();selection.removeAllRanges();selection.addRange(range);}}catch{}
}
async function finishInlineEdit(el,save=true){
 if(!el?.isContentEditable)return;
 const type=el.dataset.inlineEdit,id=el.dataset.id,field=el.dataset.field;
 const item=type==="project"?projectById(id):type==="activity"?activityById(id):marks.find(x=>x.id===id);
 const value=save?el.innerText.replace(/\r/g,"").trim():String(el.dataset.originalValue||"");
 if(item&&save&&value!==String(item[field]||"")){
  if(type==="activity"&&(backendProjectIds.has(item.project_id)||timelineActivities.some(row=>row.id===item.id))){
   try{
    const updated=await window.LifeFlowApi.updateActivity(id,{
      title:field==="title"?value:item.title,
      content:field==="content"?(value||null):(item.content||null),
      note:field==="note"?(value||null):(item.note||null),
      start_at:item.start_at,end_at:item.end_at
    });
    Object.assign(item,updated);
    timelineActivities=timelineActivities.map(row=>row.id===id?updated:row);
   }catch(error){alert(error.message||"活动保存失败");save=false;}
  }else if(type==="mark"&&backendProjectIds.has(item.project_id)){
   try{
    const updated=await window.LifeFlowApi.updateMark(id,{
      title:field==="title"?value:item.title,
      content:field==="content"?(value||null):(item.content||null),
      marked_at:item.marked_at||null
    });
    Object.assign(item,updated);
   }catch(error){alert(error.message||"重要节点保存失败");save=false;}
  }else{alert("这条记录尚未从后端加载，无法保存。请重新读取后再编辑。");save=false;}
 }
 el.contentEditable="false";el.removeAttribute("role");el.removeAttribute("aria-multiline");el.classList.remove("is-inline-editing");delete el.dataset.originalValue;
 if(save)showPage(currentPage);else el.textContent=String(item?.[field]||"");
}
$("#management-note").addEventListener("input", event => {
  if (!managementProjectStatusVerified) return;
  managementDayState.note = event.target.value;
  cacheManagementDayDraft();
  scheduleManagementDaySave();
  renderManagementCalendar();
});
$("#management-summary").addEventListener("input", event => {
  if (!managementProjectStatusVerified) return;
  managementDayState.summary = event.target.value;
  cacheManagementDayDraft();
  scheduleManagementDaySave();
  renderManagementCalendar();
});
$("#management-date-label").addEventListener("click", () => {
  const calendar = $("#management-date-calendar");
  calendar.hidden = !calendar.hidden;
  if (!calendar.hidden) renderManagementCalendar();
});
document.addEventListener("click", event => {
  const wrapper = event.target.closest(".management-date-control");
  if (!wrapper) $("#management-date-calendar").hidden = true;
});
$("#management-calendar-prev").addEventListener("click", () => { const [y,m]=managementCalendarMonth.split("-").map(Number); const d=new Date(y,m-2,1); managementCalendarMonth=`${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,"0")}`; renderManagementCalendar(); });
$("#management-calendar-next").addEventListener("click", () => { const [y,m]=managementCalendarMonth.split("-").map(Number); const d=new Date(y,m,1); managementCalendarMonth=`${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,"0")}`; renderManagementCalendar(); });
$("#management-calendar-days").addEventListener("click", event => { const button=event.target.closest("[data-management-date]"); if(button) selectManagementDate(button.dataset.managementDate); });
$("#management-entry-list").addEventListener("click", event => { const button=event.target.closest("[data-remove-management-entry]"); if(!button || !managementProjectStatusVerified)return; managementDayState.entries.splice(Number(button.dataset.removeManagementEntry),1); saveManagementDay(); renderManagementEntries(); renderManagementCalendar(); });
$("#management-entry-form").addEventListener("submit", event => {
  event.preventDefault();
  if (!managementProjectStatusVerified) return;
  const input = $("#management-entry-input");
  addManagementEntry(input.value);
  input.value = "";
  input.focus();
});
let editingActivityTimeField = "start_at";
function openActivityTimeEditor(field){
 const item=activityById(selectedActivityId),panel=$("#activity-time-editor");if(!item||!panel)return;
 editingActivityTimeField=field;const value=item[field]?new Date(item[field]):new Date();
 $("#activity-time-date").value=[value.getFullYear(),String(value.getMonth()+1).padStart(2,"0"),String(value.getDate()).padStart(2,"0")].join("-");
 $("#activity-time-clock").value=String(value.getHours()).padStart(2,"0")+":"+String(value.getMinutes()).padStart(2,"0");panel.hidden=false;
}
document.addEventListener("click",async event=>{
 const trigger=event.target.closest("[data-time-open]");
 if(trigger){event.preventDefault();openActivityTimeEditor(trigger.dataset.timeOpen);return;}
 if(event.target.closest("[data-time-cancel]")){$("#activity-time-editor").hidden=true;return;}
 if(!event.target.closest("[data-time-save]"))return;
 const item=activityById(selectedActivityId);if(!item)return;
 const date=$("#activity-time-date").value,clock=$("#activity-time-clock").value;
 if(!date||!clock){alert("请选择完整的日期和时间");return;}
 const chosen=new Date(date+"T"+clock+":00");if(Number.isNaN(chosen.getTime())){alert("日期或时间无效");return;}
 const start=editingActivityTimeField==="start_at"?chosen:new Date(item.start_at);
 const end=editingActivityTimeField==="end_at"?chosen:(item.end_at?new Date(item.end_at):null);
 if(start&&end&&end<start){alert("结束时间不能早于开始时间");return;}
 if(!(backendProjectIds.has(item.project_id)||timelineActivities.some(row=>row.id===item.id))){alert("这条活动尚未从后端加载，无法保存。");return;}
 const saveButton=event.target.closest("[data-time-save]");saveButton.disabled=true;
 try{const updated=await window.LifeFlowApi.updateActivity(item.id,{title:item.title,content:item.content||null,note:item.note||null,start_at:start.toISOString(),end_at:end?end.toISOString():null});
 Object.assign(item,updated);timelineActivities=timelineActivities.map(row=>row.id===item.id?updated:row);$("#activity-time-editor").hidden=true;renderActivityDetail();
 }catch(error){alert(error.message||"时间保存失败");}finally{saveButton.disabled=false;}
});
document.addEventListener("click",event=>{const el=event.target.closest("[data-inline-edit]");if(el&&!el.isContentEditable)beginInlineEdit(el,event);});
document.addEventListener("keydown",event=>{const el=event.target.closest?.("[data-inline-edit][contenteditable=true]");if(!el)return;if(event.key==="Escape"){event.preventDefault();finishInlineEdit(el,false);}else if(event.key==="Enter"&&!event.shiftKey&&!event.isComposing){event.preventDefault();finishInlineEdit(el,true);}});
document.addEventListener("focusout",event=>{const el=event.target.closest?.("[data-inline-edit][contenteditable=true]");if(el)finishInlineEdit(el,true);});
function updateTrashCount(){const el=$("#trash-count");const count=backendActivityTrash.length+backendMarkTrash.length;if(el)el.textContent=count?String(count):"";}
function editField(label,name,value,type="text"){const safe=escapeHtml(value||"");const required=name==="name"?" required":"";if(type==="textarea")return `<label>${label}<textarea name="${name}" rows="5">${safe}</textarea></label>`;return `<label>${label}<input name="${name}" type="${type}" value="${safe}"${required}></label>`;}
let editingItem=null;
function openEdit(type,id){
 const item=type==="project"?projectById(id):(type==="activity"||type==="reflection"||type==="correction")?activityById(id):marks.find(x=>x.id===id);
 if(!item || (type==="project" ? Boolean(item.archived_at) : isArchivedProject(item.project_id)))return;editingItem={type,id};
 let fields="";
 if(type==="project")fields=editField("项目名称","name",item.name)+editField("项目描述","description",item.description,"textarea")+`<fieldset class="edit-project-tags"><legend>项目标签</legend><div class="tag-options">${tags.map(tag=>`<label class="tag-option"><input type="checkbox" name="project_tags" value="${tag.id}" ${(item.tags||[]).includes(tag.id)?"checked":""}><span>${escapeHtml(tag.name)}</span></label>`).join("")||"暂无可选标签"}</div></fieldset>`;
 if(type==="reflection")fields=editField("我的心得","reflection",item.reflection,"textarea");
 if(type==="activity")fields=editField("活动标题","title",item.title)+editField("活动内容","content",item.content,"textarea")+editField("开始时间","start_at",item.start_at?new Date(item.start_at).toISOString().slice(0,16):"","datetime-local")+editField("结束时间","end_at",item.end_at?new Date(item.end_at).toISOString().slice(0,16):"","datetime-local")+editField("Note","note",item.note,"textarea");
 if(type==="correction")fields=editField("事项标题","title",item.title)+editField("所属项目","project_id",item.project_id)+editField("开始时间","start_at",item.start_at,"datetime-local")+editField("结束时间","end_at",item.end_at,"datetime-local");
 if(type==="mark")fields=editField("节点标题","title",item.title)+editField("节点内容","content",item.content,"textarea")+editField("节点日期","marked_at",item.marked_at,"date");
 $("#edit-title").textContent=type==="reflection"?"补充心得":type==="correction"?"纠正归档记录":type==="activity"?"编辑活动记录":type==="project"?"编辑项目":"编辑重要节点";
 $("#edit-fields").innerHTML=fields;$("#edit-dialog").showModal();
}
$("#edit-form").addEventListener("submit",async e=>{
 e.preventDefault();if(!editingItem)return;
 const form=new FormData(e.currentTarget);const item=editingItem.type==="project"?projectById(editingItem.id):(editingItem.type==="activity"||editingItem.type==="reflection")?activityById(editingItem.id):marks.find(x=>x.id===editingItem.id);
 if(!item)return;
 if(editingItem.type==="project"){
  const name=String(form.get("name")||"").trim();
  if(!name){const input=e.currentTarget.elements.namedItem("name");input.setCustomValidity("项目名称不能为空");input.reportValidity();input.setCustomValidity("");return;}
  const description=String(form.get("description")||"").trim(),nextTags=form.getAll("project_tags").map(String);
  if(backendProjectIds.has(item.id)){
    window.LifeFlowApi.updateProject(item.id,{name,description:description||null,outline:item.outline||null,tags:nextTags}).then(updated=>{
      Object.assign(item,updated,{tags:nextTags});$("#edit-dialog").close();showPage(currentPage);
    }).catch(error=>alert(error.message||"项目保存失败"));
    return;
  }
  alert("项目尚未从后端加载，无法保存。请重新读取后再编辑。");return;
 }
 else if(editingItem.type==="activity"){
  const title=String(form.get("title")||"").trim();
  const startRaw=String(form.get("start_at")||""),endRaw=String(form.get("end_at")||"");
  const start_at=startRaw?new Date(startRaw).toISOString():null,end_at=endRaw?new Date(endRaw).toISOString():null;
  if(!title){alert("活动标题不能为空");return;}
  if(start_at&&end_at&&new Date(end_at)<new Date(start_at)){alert("结束时间不能早于开始时间");return;}
  if(backendProjectIds.has(item.project_id)||timelineActivities.some(row=>row.id===item.id)){
    try{
      const updated=await window.LifeFlowApi.updateActivity(item.id,{title,content:String(form.get("content")||"").trim()||null,note:String(form.get("note")||"").trim()||null,start_at,end_at});
      Object.assign(item,updated);
      timelineActivities=timelineActivities.map(row=>row.id===item.id?updated:row);
      $("#edit-dialog").close();showPage(currentPage);
    }catch(error){alert(error.message||"活动保存失败");}
    return;
  }
  alert("活动尚未从后端加载，无法保存。请重新读取后再编辑。");return;
 }
 else if(editingItem.type==="reflection")item.reflection=String(form.get("reflection")||"").trim();
 else if(editingItem.type==="correction"){
 const old={title:item.title,project_id:item.project_id,start_at:item.start_at,end_at:item.end_at};
 item.title=String(form.get("title")||"").trim();item.project_id=String(form.get("project_id")||"").trim();item.start_at=String(form.get("start_at")||"")||null;item.end_at=String(form.get("end_at")||"")||null;
 item.corrections=Array.isArray(item.corrections)?item.corrections:[];item.corrections.push({corrected_at:new Date().toISOString(),old,new:{title:item.title,project_id:item.project_id,start_at:item.start_at,end_at:item.end_at}});
 }
 else if(editingItem.type==="mark"){
  const title=String(form.get("title")||"").trim();
  const content=String(form.get("content")||"").trim();
  const marked_at=String(form.get("marked_at")||"")||null;
  if(!title){alert("节点标题不能为空");return;}
  if(backendProjectIds.has(item.project_id)){
    try{
      const updated=await window.LifeFlowApi.updateMark(item.id,{title,content:content||null,marked_at});
      Object.assign(item,updated);
    }catch(error){alert(error.message||"重要节点保存失败");return;}
  }else{alert("重要节点尚未从后端加载，无法保存。");return;}
 }
 persistState();$("#edit-dialog").close();showPage(currentPage);
});
async function trashItem(type,id){
 if(type==="project"){alert("项目请使用“归档项目”，归档会完整保留项目及其活动和重要节点。");return;}
 if(type==="activity"){
  const item=activityById(id);if(!item)return;
  try{
   const deleted=await window.LifeFlowApi.deleteActivity(id);
   backendActivityTrash=[deleted,...backendActivityTrash.filter(row=>row.id!==id)];
   backendActivityIds.add(id);
   activities=activities.filter(row=>row.id!==id);
   timelineActivities=timelineActivities.filter(row=>row.id!==id);
  }catch(error){alert(error.message||"活动移入回收站失败");return;}
 }else if(type==="mark"){
  const item=marks.find(x=>x.id===id);if(!item)return;
  try{
   const deleted=await window.LifeFlowApi.deleteMark(id);
   backendMarkTrash=[deleted,...backendMarkTrash.filter(row=>row.id!==id)];
   marks=marks.filter(row=>row.id!==id);
  }catch(error){alert(error.message||"重要节点移入回收站失败");return;}
 }
 updateTrashCount();
 if(type==="activity"&&currentPage==="activity-detail"){showPage(activityReturnPage);return;}
 showPage(currentPage);
}
async function loadDeletedActivitiesFromApi(){
 try{
  const [activityRows,markRows,projectRows]=await Promise.all([
    window.LifeFlowApi.listDeletedActivities(),
    window.LifeFlowApi.listDeletedMarks(),
    window.LifeFlowApi.listProjects(true)
  ]);
  const previous=new Map(projects.map(project=>[project.id,project]));
  projects.splice(0,projects.length,...projectRows.map(project=>{
    const old=previous.get(project.id)||{};
    return {...withProjectAppearance({...old,...project}),tags:project.tags||[]};
  }));
  backendProjectIds=new Set(projectRows.map(project=>project.id));
  backendActivityTrash=activityRows;backendMarkTrash=markRows;renderTrash();
 }catch(error){console.error("读取后端回收站失败：",error);const box=$("#trash-list");if(box&&!trash.length)box.innerHTML=`<p class="empty-state">暂时无法读取后端回收站：${escapeHtml(error.message||"请检查 API 服务")}</p>`;}
}
function renderTrash(){
 const box=$("#trash-list");if(!box)return;updateTrashCount();
 const backendRows=backendActivityTrash.map(activity=>`<article class="trash-row"><div><small>活动记录 · 删除于 ${activity.deleted_at?new Date(activity.deleted_at).toLocaleDateString("zh-CN"):"最近"}</small><strong>${escapeHtml(activity.title)}</strong><small>${escapeHtml(projectName(activity.project_id))}</small></div><div class="trash-actions"><button class="secondary-button" data-restore-activity="${activity.id}">恢复</button></div></article>`).join("");
 const markRows=backendMarkTrash.map(mark=>`<article class="trash-row"><div><small>重要节点 · 删除于 ${mark.deleted_at?new Date(mark.deleted_at).toLocaleDateString("zh-CN"):"最近"}</small><strong>${escapeHtml(mark.title)}</strong><small>${escapeHtml(projectName(mark.project_id))}</small></div><div class="trash-actions"><button class="secondary-button" data-restore-mark="${mark.id}">恢复</button></div></article>`).join("");
 box.innerHTML=backendRows+markRows||'<p class="empty-state">回收站是空的。暂时没有需要处理的记录。</p>';
}
let deleteConfirmResolver=null;
function askDeleteConfirmation({title="确认删除",message="确定要将这条内容移入回收站吗？",action="移入回收站",permanent=false}={}){
 const dialog=$("#delete-confirm-dialog");
 $("#delete-confirm-title").textContent=title;
 $("#delete-confirm-message").textContent=message;
 const accept=dialog.querySelector("[data-delete-accept]");
 accept.textContent=action;accept.classList.toggle("is-permanent",permanent);
 dialog.showModal();
 return new Promise(resolve=>{deleteConfirmResolver=resolve;});
}
function closeDeleteConfirmation(accepted){
 const dialog=$("#delete-confirm-dialog");if(dialog.open)dialog.close();
 if(deleteConfirmResolver){const resolve=deleteConfirmResolver;deleteConfirmResolver=null;resolve(accepted);}
}
document.querySelector("[data-delete-cancel]")?.addEventListener("click",()=>closeDeleteConfirmation(false));
document.querySelector("[data-delete-accept]")?.addEventListener("click",()=>closeDeleteConfirmation(true));
$("#delete-confirm-dialog")?.addEventListener("click",event=>{if(event.target.id==="delete-confirm-dialog")closeDeleteConfirmation(false);});
$("#delete-confirm-dialog")?.addEventListener("cancel",event=>{event.preventDefault();closeDeleteConfirmation(false);});
function showProjectActionsMenu(projectId,trigger){
 const menu=$("#item-menu"),project=projectById(projectId);if(!menu||!project)return;
 const addItem=project.archived_at?"":`<button class="project-menu-item" data-action="new-activity" data-project-id="${project.id}"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg><span>记录活动</span></button>`;
 const archiveItem=project.archived_at?`<button class="project-menu-item" data-restore-project="${project.id}"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h11l3 3v13H5zM8 4v6h8V4M9 20v-6h6v6"/></svg><span>恢复项目</span></button>`:`<button class="project-menu-item" data-archive-project="${project.id}"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h16v4H4zM6 8v12h12V8M10 12h4"/></svg><span>归档项目</span></button>`;
 menu.innerHTML=`${addItem}${archiveItem}`;
 const rect=trigger.getBoundingClientRect();menu.hidden=false;menu.classList.add("project-actions-menu");menu.style.left=Math.min(rect.right-190,innerWidth-206)+"px";menu.style.top=Math.min(rect.bottom+7,innerHeight-150)+"px";trigger.setAttribute("aria-expanded","true");
}
// Handle project action trigger before page-level bubbling handlers.
document.addEventListener("click",event=>{
 const target=event.target instanceof Element?event.target:null;
 const trigger=target?.closest("[data-project-actions]");
 if(!trigger)return;
 event.preventDefault();event.stopPropagation();
 showProjectActionsMenu(trigger.dataset.projectActions,trigger);
},true);
function showItemMenu(type,id,x,y){
 const menu=$("#item-menu");menu.classList.remove("project-actions-menu");menu.innerHTML=`<button data-menu-edit="${type}" data-id="${id}">✎　编辑可修改内容</button>${type==="project"?"":`<button class="danger" data-menu-delete="${type}" data-id="${id}">⌫　移入回收站</button>`}`;
 menu.hidden=false;menu.style.left=Math.min(x,innerWidth-210)+"px";menu.style.top=Math.min(y,innerHeight-100)+"px";
}
document.addEventListener("contextmenu",e=>{
 const target=e.target.closest("[data-project],[data-activity],[data-mark]");
 if(!target)return;
 const type=target.hasAttribute("data-project")?"project":target.hasAttribute("data-activity")?"activity":"mark";
 const id=target.dataset.project||target.dataset.activity||target.dataset.mark;
 const activity=type==="activity"?activityById(id):null;
 
 const owner=type==="project"?projectById(id):type==="activity"?projectById(activity?.project_id):projectById(marks.find(m=>m.id===id)?.project_id);
 if(owner?.archived_at)return;
 e.preventDefault();showItemMenu(type,id,e.clientX,e.clientY);
});
// Bind directly to the timeline button. This avoids interference from document-level delegated handlers.
const timelineRecordTrigger=$("#timeline-record-trigger");
const timelineRecordOptions=$("#timeline-record-options");
if(timelineRecordTrigger&&timelineRecordOptions){
 timelineRecordTrigger.addEventListener("click",event=>{
  event.preventDefault();event.stopPropagation();
  const willOpen=timelineRecordOptions.hidden;
  timelineRecordOptions.hidden=!willOpen;
  timelineRecordTrigger.setAttribute("aria-expanded",String(willOpen));
 });
 document.addEventListener("click",event=>{
  if(event.target instanceof Element&&event.target.closest("#timeline-record-menu"))return;
  timelineRecordOptions.hidden=true;
  timelineRecordTrigger.setAttribute("aria-expanded","false");
 });
 document.addEventListener("keydown",event=>{
  if(event.key==="Escape"){timelineRecordOptions.hidden=true;timelineRecordTrigger.setAttribute("aria-expanded","false");}
 });
}
document.addEventListener("click",e=>{
 const archiveButton=e.target.closest("[data-archive-project]");
 if(archiveButton){
  const project=projectById(archiveButton.dataset.archiveProject);if(!project)return;
  if(!backendProjectIds.has(project.id)){alert("项目尚未从后端加载，无法归档。");return;}
  window.LifeFlowApi.archiveProject(project.id).then(updated=>{Object.assign(project,updated);showPage("projects");}).catch(error=>alert(error.message||"归档失败"));
  return;
}
 const restoreProject=e.target.closest("[data-restore-project]");
 if(restoreProject){
  const project=projectById(restoreProject.dataset.restoreProject);if(!project)return;
  if(!backendProjectIds.has(project.id)){alert("项目尚未从后端加载，无法恢复。");return;}
  window.LifeFlowApi.restoreProject(project.id).then(updated=>{Object.assign(project,updated);if(currentPage==="project-detail")showPage("projects");else renderArchive();}).catch(error=>alert(error.message||"恢复项目失败"));
  return;
}
 const directDelete=e.target.closest("[data-delete-direct]");if(directDelete){const type=directDelete.dataset.deleteDirect,id=directDelete.dataset.id;const activity=type==="activity"?activityById(id):null;const owner=type==="project"?projectById(id):type==="activity"?projectById(activity?.project_id):projectById(marks.find(m=>m.id===id)?.project_id);if(owner?.archived_at)return;const config=type==="project"?{title:"删除这个项目？",message:"项目及其活动记录、重要节点会一起移入回收站。"}:type==="activity"?{title:"删除这条活动记录？",message:"这条活动记录将移入回收站，之后仍可恢复。"}:{title:"删除这个重要节点？",message:"这个重要节点将移入回收站，之后仍可恢复。"};askDeleteConfirmation({...config,action:"移入回收站"}).then(ok=>{if(ok)trashItem(type,id);});return;}
 const edit=e.target.closest("[data-edit]");if(edit&&!e.target.closest("[data-inline-edit]")){openEdit(edit.dataset.edit,edit.dataset.id);return;}
 const menuTrigger=e.target.closest("[data-item-menu]");if(menuTrigger){const r=menuTrigger.getBoundingClientRect();showItemMenu(menuTrigger.dataset.itemMenu,menuTrigger.dataset.id,r.right,r.bottom);return;}
 const menuEdit=e.target.closest("[data-menu-edit]");if(menuEdit){$("#item-menu").hidden=true;openEdit(menuEdit.dataset.menuEdit,menuEdit.dataset.id);return;}
 const menuDelete=e.target.closest("[data-menu-delete]");if(menuDelete){$("#item-menu").hidden=true;const type=menuDelete.dataset.menuDelete,id=menuDelete.dataset.id;const activity=type==="activity"?activityById(id):null;const owner=type==="project"?projectById(id):type==="activity"?projectById(activity?.project_id):projectById(marks.find(m=>m.id===id)?.project_id);if(owner?.archived_at)return;askDeleteConfirmation({title:"移入回收站？",message:"这条内容之后仍可从回收站恢复。",action:"移入回收站"}).then(ok=>{if(ok)trashItem(type,id);});return;}
  const restoreMark=e.target.closest("[data-restore-mark]");if(restoreMark){
  const id=restoreMark.dataset.restoreMark;
  window.LifeFlowApi.restoreMark(id).then(restored=>{
    backendMarkTrash=backendMarkTrash.filter(row=>row.id!==id);marks=marks.filter(row=>row.id!==id);marks.push(restored);
    renderTrash();updateTrashCount();if(currentPage==="marks")renderMarks();if(currentPage==="review")renderReview();if(currentPage==="project-detail")loadProjectDetailFromApi(selectedProjectId);
  }).catch(error=>alert(error.message||"恢复重要节点失败"));return;
}
  const restoreActivity=e.target.closest("[data-restore-activity]");if(restoreActivity){
  const id=restoreActivity.dataset.restoreActivity;
  window.LifeFlowApi.restoreActivity(id).then(restored=>{
    backendActivityTrash=backendActivityTrash.filter(row=>row.id!==id);
    activities=activities.filter(row=>row.id!==id);activities.push(restored);backendActivityIds.add(id);
    timelineActivities=timelineActivities.filter(row=>row.id!==id);
    if(restored.start_at&&localDateString(new Date(restored.start_at))===selectedDate)timelineActivities.push(restored);
    renderTrash();updateTrashCount();
    if(currentPage==="review")renderReview();
    if(currentPage==="today")renderTimelineActivities();
    if(currentPage==="project-detail")loadProjectDetailFromApi(selectedProjectId);
  }).catch(error=>alert(error.message||"恢复活动失败"));
  return;
}
 if(!e.target.closest("#item-menu"))$("#item-menu").hidden=true;
});
document.addEventListener("keydown",e=>{if(e.key==="Escape")$("#item-menu").hidden=true;});
document.querySelectorAll("[data-close-edit]").forEach(b=>b.addEventListener("click",()=>$("#edit-dialog").close()));

function renderProjectTagOptions(selected = []) {
  $("#project-tag-options").innerHTML = tags.length ? tags.map(tag => `<label class="tag-option"><input type="checkbox" value="${tag.id}" ${selected.includes(tag.id)?"checked":""}><span>${escapeHtml(tag.name)}</span></label>`).join("") : '<span class="tag-empty">还没有标签，先到标签管理添加。</span>';
}
function renderArchive() {
  const archived = projects.filter(project => project.archived_at).sort((a,b)=>(b.archived_at||"").localeCompare(a.archived_at||""));
  const groups = tags.map(tag=>({id:tag.id,name:tag.name,projects:archived.filter(project=>(project.tags||[]).includes(tag.id))})).filter(group=>group.projects.length);
  const untagged=archived.filter(project=>!(project.tags||[]).some(id=>tags.some(tag=>tag.id===id)));
  const renderGroup=(name,rows,key)=>{
    if(!rows.length)return "";
    const card=project=>{
      const count=activities.filter(a=>a.project_id===project.id).length;
      const date=new Date(project.archived_at).toLocaleDateString("zh-CN");
      return `<article class="archive-project-row"><button type="button" class="archive-project-open" data-project="${escapeHtml(project.id)}"><span class="project-symbol symbol-${escapeHtml(project.tone||"green")}">${escapeHtml(project.symbol||"◈")}</span><span class="archive-project-copy"><strong>${escapeHtml(project.name)}</strong></span></button><button type="button" class="secondary-button archive-restore" data-restore-project="${escapeHtml(project.id)}">恢复</button></article>`;
    };
    const recent=rows.slice(0,3),older=rows.slice(3);
    return `<section class="archive-group"><div class="archive-group-heading"><span class="tag-chip">${escapeHtml(name)}</span><span class="archive-group-count">${rows.length} 个项目</span></div><div class="archive-project-list">${recent.map(card).join("")}</div>${older.length?`<details class="archive-more"><summary>显示其余 ${older.length} 个项目</summary><div class="archive-project-list">${older.map(card).join("")}</div></details>`:""}</section>`;
  };
  $("#archive-list").innerHTML=groups.map(group=>renderGroup(group.name,group.projects,group.id)).join("")+renderGroup("未分类",untagged,"untagged");
}
async function loadTagsFromApi(){
  const box=$("#tag-list");
  try{
    tags=await window.LifeFlowApi.listTags();
    renderTags();
  }catch(error){
    box.innerHTML=`<div class="empty-state"><strong>暂时无法读取标签</strong><p>${escapeHtml(error.message||"请检查 API 服务。")}</p></div>`;
  }
}
function renderTags() {
  $("#tag-list").innerHTML = tags.length ? tags.map(tag => {
    const count = projects.filter(project=>(project.tags||[]).includes(tag.id)).length;
    return `<div class="tag-row"><span class="tag-chip">${escapeHtml(tag.name)}</span><span class="tag-usage">${count} 个项目</span><button type="button" class="tag-delete" data-delete-tag="${tag.id}" aria-label="删除标签 ${escapeHtml(tag.name)}">×</button></div>`;
  }).join("") : '<p class="empty-state">还没有标签，添加几个常用分类吧。</p>';
}
$("#tag-create-form").addEventListener("submit",async event=>{
  event.preventDefault();
  const input=$("#new-tag-name"),name=input.value.trim();
  if(!name)return;
  if(tags.some(tag=>tag.name.toLocaleLowerCase()===name.toLocaleLowerCase())){input.setCustomValidity("这个标签已经存在");input.reportValidity();input.setCustomValidity("");return;}
  try{
    const created=await window.LifeFlowApi.createTag(name);
    tags=[...tags,created].sort((a,b)=>a.name.localeCompare(b.name,"zh-CN"));
    input.value="";renderTags();renderProjects();renderArchive();
  }catch(error){alert(error.message||"标签创建失败");}
});
$("#tag-list").addEventListener("click",async event=>{
  const button=event.target.closest("[data-delete-tag]");if(!button)return;
  const id=button.dataset.deleteTag;
  try{
    await window.LifeFlowApi.deleteTag(id);
    tags=tags.filter(tag=>tag.id!==id);
    projects.forEach(project=>{project.tags=(project.tags||[]).filter(tagId=>tagId!==id);});
    renderTags();renderProjects();renderArchive();
  }catch(error){alert(error.message||"标签删除失败");}
});

function setupActivityTimePicker(prefix) {
  const hour = $(`#record-${prefix}-hour`);
  const minute = $(`#record-${prefix}-minute`);
  if (!hour || hour.dataset.ready) return;
  hour.innerHTML = '<option value="">时</option>' + Array.from({length:24},(_,i)=>`<option value="${String(i).padStart(2,"0")}">${String(i).padStart(2,"0")}</option>`).join("");
  minute.innerHTML = '<option value="">分</option>' + Array.from({length:60},(_,i)=>`<option value="${String(i).padStart(2,"0")}">${String(i).padStart(2,"0")}</option>`).join("");
  hour.dataset.ready = "true";
  const sync = () => {
    const date = $(`#record-${prefix}-date`).value;
    const h = hour.value, m = minute.value;
    $(`#record-${prefix}`).value = date && h !== "" && m !== "" ? `${date}T${h}:${m}` : "";
  };
  [$(`#record-${prefix}-date`),hour,minute].forEach(control=>control.addEventListener("change",sync));
}
function setActivityTimePicker(prefix, value) {
  setupActivityTimePicker(prefix);
  const date = $(`#record-${prefix}-date`);
  const hour = $(`#record-${prefix}-hour`);
  const minute = $(`#record-${prefix}-minute`);
  if (value) {
    const [day,time] = value.split("T");
    date.value = day || "";
    hour.value = time?.slice(0,2) || "";
    minute.value = time?.slice(3,5) || "";
  } else {
    date.value = "";
    hour.value = "";
    minute.value = "";
  }
  $(`#record-${prefix}`).value = value;
}
function syncActivityTimePickers() {
  ["start","end"].forEach(prefix=>{
    const date = $(`#record-${prefix}-date`).value;
    const hour = $(`#record-${prefix}-hour`).value;
    const minute = $(`#record-${prefix}-minute`).value;
    $(`#record-${prefix}`).value = date && hour !== "" && minute !== "" ? `${date}T${hour}:${minute}` : "";
  });
}

function openDialog(type, projectId = null, activityId = null) {
  const form = $("#record-form");
  form.reset();
  $("#record-type").value = type;
  const isProject = type === "project";
  const isActivity = type === "activity";
  const isMark = type === "mark";
  $("#project-tags-field").hidden = !isProject;
  $("#dialog-title").textContent = isProject ? "新建项目" : isMark ? "添加重要节点" : "记录一段活动";
  $("#project-field").hidden = !isActivity && !isMark;
  $("#activity-field").hidden = !isMark;
  $("#content-field").hidden = false;
  $("#note-field").hidden = !isActivity;
  $("#time-fields").hidden = !isActivity;
  $("#mark-date-field").hidden = !isMark;
  $("#mark-time-field").hidden = !isMark;
  $("#record-project").required = isActivity || isMark;
  // The project detail page already provides the project context. Keep it fixed
  // there; the timeline/global entry point still lets the user choose a project.
  const availableProjects = [...new Map([...projects, ...timelineProjects].map(project => [project.id, project])).values()]
    .filter(project => !project.archived_at);
  const fixedProject = isActivity && projectId
    ? availableProjects.find(project => project.id === projectId) || projectById(projectId)
    : null;
  const projectSelect = $("#record-project");
  projectSelect.innerHTML = fixedProject
    ? `<option value="${escapeHtml(fixedProject.id)}">${escapeHtml(fixedProject.name)}</option>`
    : '<option value="">选择一个项目</option>' + availableProjects.map(project => `<option value="${project.id}">${escapeHtml(project.name)}</option>`).join("");
  projectSelect.disabled = Boolean(fixedProject);
  const submitButton = $("#record-form").querySelector('button[type="submit"]');
  submitButton.disabled = isActivity && (fixedProject ? Boolean(fixedProject.archived_at) : availableProjects.length === 0);
  $("#record-form-hint").textContent = isActivity
    ? (fixedProject ? `这段活动将记录在「${fixedProject.name}」中。` : availableProjects.length ? "活动将保存到后端数据库。" : "后端还没有可用项目；先创建项目后，才能记录活动。")
    : isMark ? "重要节点将保存到后端数据库。" : "项目及其标签将保存到后端数据库。";
  $("#record-form-hint").classList.remove("form-hint-error");
  if (projectId) $("#record-project").value = projectId;
  $("#record-activity").innerHTML = '<option value="">不关联具体活动</option>' + activities.filter(a => !projectId || a.project_id === projectId).map(a => `<option value="${a.id}">${escapeHtml(a.title)}</option>`).join("");
  if (activityId) $("#record-activity").value = activityId;
  setActivityTimePicker("start", today());
  setActivityTimePicker("end", today());
  $("#record-marked").value = selectedDate;
  const nowForMark = new Date();
  $("#record-marked-time").value = String(nowForMark.getHours()).padStart(2,"0")+":"+String(nowForMark.getMinutes()).padStart(2,"0");
  if (isProject) {
    renderProjectTagOptions([]);
    $("#project-field").hidden = true;
    $("#record-title").placeholder = "项目名称";
    $("#record-content").placeholder = "项目描述（可以先留空）";
  } else {
    $("#record-title").placeholder = isMark ? "这个时刻为什么值得记住？" : "这段时间发生了什么？";
    $("#record-content").placeholder = isMark ? "补充这个节点的意义（可以先留空）" : "记录具体发生的事情（可以先留空）";
  }
  $("#record-dialog").showModal();
}

function setTimelineTagEditable(editable) {
  ["#timeline-tag-title","#timeline-tag-content","#timeline-tag-date","#timeline-tag-time"].forEach(selector=>{
    $(selector).readOnly=!editable;
  });
  $("#timeline-tag-dialog").classList.toggle("is-editing",editable);
  $("#timeline-tag-edit").hidden=!$("#timeline-tag-id").value||editable;
  $("#timeline-tag-cancel-edit").hidden=!editable||!$("#timeline-tag-id").value;
  $("#timeline-tag-delete").hidden=!editable||!$("#timeline-tag-id").value;
  $("#timeline-tag-save").hidden=!editable;
  $("#timeline-tag-hint").hidden=!editable;
}
function openTimelineTagDialog(tag=null) {
  const dialog=$("#timeline-tag-dialog"), form=$("#timeline-tag-form");
  form.reset();
  $("#timeline-tag-id").value=tag?.id||"";
  $("#timeline-tag-dialog-title").textContent=tag?"时间便签":"贴一张便签";
  $("#timeline-tag-title").value=tag?.title||"";
  $("#timeline-tag-content").value=tag?.content||"";
  const date=tag?.tagged_at?new Date(tag.tagged_at):new Date(`${selectedDate}T${new Date().getHours().toString().padStart(2,"0")}:${new Date().getMinutes().toString().padStart(2,"0")}`);
  $("#timeline-tag-date").value=localDateString(date);
  $("#timeline-tag-time").value=`${String(date.getHours()).padStart(2,"0")}:${String(date.getMinutes()).padStart(2,"0")}`;
  $("#timeline-tag-edit").hidden=!tag;
  $("#timeline-tag-delete").hidden=true;
  $("#timeline-tag-save").hidden=!!tag;
  $("#timeline-tag-cancel-edit").hidden=true;
  $("#timeline-tag-hint").textContent="便签会固定在所选日期和时刻的时间轴上。";
  setTimelineTagEditable(!tag);
  dialog.showModal();
}
$("#timeline-tag-edit").addEventListener("click",()=>setTimelineTagEditable(true));
$("#timeline-tag-cancel-edit").addEventListener("click",()=>{
  const id=$("#timeline-tag-id").value;
  const tag=timelineTags.find(row=>row.id===id);
  if(tag)openTimelineTagDialog(tag);
});
all("[data-close-timeline-tag]").forEach(button=>button.addEventListener("click",()=>$("#timeline-tag-dialog").close()));
$("#timeline-tag-form").addEventListener("submit",async event=>{
  event.preventDefault();
  const id=$("#timeline-tag-id").value;
  if(id && $("#timeline-tag-save").hidden)return;
  const date=$("#timeline-tag-date").value, time=$("#timeline-tag-time").value;
  if(!date||!time)return;
  const save=$("#timeline-tag-save"),hint=$("#timeline-tag-hint");
  save.disabled=true;
  try{
    const input={title:$("#timeline-tag-title").value.trim(),content:$("#timeline-tag-content").value.trim()||null,tagged_at:new Date(`${date}T${time}:00`).toISOString()};
    if(id)await window.LifeFlowApi.updateTimelineTag(id,input);
    else await window.LifeFlowApi.createTimelineTag(input);
    $("#timeline-tag-dialog").close();
    if(date===selectedDate)renderToday();
    else {selectedDate=date;calendarMonth=date.slice(0,7);renderToday();}
  }catch(error){hint.textContent=error.message||"便签保存失败，请检查后端服务。";}
  finally{save.disabled=false;}
});
$("#timeline-tag-delete").addEventListener("click",async()=>{
  const id=$("#timeline-tag-id").value;if(!id)return;
  const button=$("#timeline-tag-delete");button.disabled=true;
  try{await window.LifeFlowApi.deleteTimelineTag(id);$("#timeline-tag-dialog").close();renderToday();}
  catch(error){$("#timeline-tag-hint").textContent=error.message||"便签删除失败";}
  finally{button.disabled=false;}
});
document.addEventListener("click",event=>{
  const pin=event.target.closest("[data-timeline-tag]");
  if(!pin)return;
  const tag=timelineTags.find(row=>row.id===pin.dataset.timelineTag);
  if(tag)openTimelineTagDialog(tag);
});

$("#record-form").addEventListener("submit", async event => {
  event.preventDefault();
  syncActivityTimePickers();
  const type = $("#record-type").value;
  const title = $("#record-title").value.trim();
  const content = $("#record-content").value.trim();
  const note = $("#record-note").value.trim();
  const id = crypto.randomUUID();
  const hint = $("#record-form-hint");
  hint.classList.remove("form-hint-error");

  if (type === "project") {
    const selectedTags = all("#project-tag-options input:checked").map(input=>input.value);
    try{
      const created=await window.LifeFlowApi.createProject({name:title,description:content||null,outline:null,tags:selectedTags});
      projects.push({...withProjectAppearance(created),tags:created.tags||selectedTags,outline_versions:[{version:1,content:"",created_at:created.created_at}],current_outline_version:1,selected_outline_version:1});
      backendProjectIds.add(created.id);
      $("#record-dialog").close();showPage("projects");
    }catch(error){hint.textContent=error.message||"项目创建失败，请检查后端服务。";hint.classList.add("form-hint-error");}
    return;
  }

  const projectId = $("#record-project").value;
  if (type === "activity") {
    if (!projects.concat(timelineProjects).some(project=>project.id===projectId && !project.archived_at)) {
      hint.textContent = "请选择一个后端中的有效项目。";
      hint.classList.add("form-hint-error");
      return;
    }
    const toTimestamp = value => value ? new Date(value).toISOString() : null;
    try {
      await window.LifeFlowApi.createActivity({
        project_id:projectId,
        title,
        content:content || null,
        note:note || null,
        start_at:toTimestamp($("#record-start").value),
        end_at:toTimestamp($("#record-end").value)
      });
      $("#record-dialog").close();
      showPage("today");
    } catch (error) {
      hint.textContent = error.message || "保存失败，请检查后端服务。";
      hint.classList.add("form-hint-error");
    }
    return;
  }

  if (!projectId || !projectById(projectId)) {
    hint.textContent = "请选择一个项目。";
    hint.classList.add("form-hint-error");
    return;
  }
  if (!backendProjectIds.has(projectId)) {
    hint.textContent = "该项目尚未同步到后端，暂时无法创建重要节点。";
    hint.classList.add("form-hint-error");
    return;
  }
  const activityId = $("#record-activity").value || null;
  if (activityId && activityById(activityId)?.project_id !== projectId) {
    hint.textContent = "关联活动必须属于所选项目。";
    hint.classList.add("form-hint-error");
    return;
  }
  try {
    const created = await window.LifeFlowApi.createMark({
      project_id:projectId,
      activity_id:activityId,
      title,
      content:content || null,
      marked_at:$("#record-marked").value && $("#record-marked-time").value ? new Date(`${$("#record-marked").value}T${$("#record-marked-time").value}:00`).toISOString() : null
    });
    marks = marks.filter(mark=>mark.id!==created.id).concat(created);
    $("#record-dialog").close();
    showPage("marks");
  } catch (error) {
    hint.textContent = error.message || "重要节点保存失败，请检查后端服务。";
    hint.classList.add("form-hint-error");
  }
});

document.addEventListener("change",event=>{
 const versionPicker=event.target.closest("[data-outline-version]");if(versionPicker){const p=projectById(selectedProjectId);if(!p||p.archived_at)return;p.selected_outline_version=Number(versionPicker.value);renderProjectDetail();return;}
 const picker = event.target.closest(".project-calendar-date-picker");
  if (!picker || !picker.value) return;
  projectCalendarSelectedDate = picker.value;
  projectCalendarMonth = picker.value.slice(0, 7);
  renderProjectDetail();
});
function showTrajectoryTooltip(node){
 if(!node)return;
 let tip=document.getElementById("project-trajectory-float");
 if(!tip){tip=document.createElement("div");tip.id="project-trajectory-float";tip.className="project-trajectory-float";tip.setAttribute("role","tooltip");document.body.appendChild(tip);}
 tip.innerHTML=`<span>${escapeHtml(node.dataset.trajectoryDate||"")}</span><strong>${escapeHtml(node.dataset.tooltipTitle||"记录")}</strong><small>${escapeHtml(node.dataset.tooltipMeta||"")}</small>`;
 const r=node.getBoundingClientRect();tip.style.left="0px";tip.style.top="0px";tip.classList.add("is-visible");
 const box=tip.getBoundingClientRect();let left=r.left+r.width/2-box.width/2;left=Math.max(12,Math.min(window.innerWidth-box.width-12,left));
 let top=r.top-box.height-13;if(top<10)top=Math.min(window.innerHeight-box.height-10,r.bottom+13);
 tip.style.left=left+"px";tip.style.top=top+"px";
}
function hideTrajectoryTooltip(){document.getElementById("project-trajectory-float")?.classList.remove("is-visible");}
document.addEventListener("pointerover",event=>{const node=event.target.closest?.("[data-trajectory-date]");if(node)showTrajectoryTooltip(node);});
document.addEventListener("pointerout",event=>{const node=event.target.closest?.("[data-trajectory-date]");if(node&&!node.contains(event.relatedTarget))hideTrajectoryTooltip();});
document.addEventListener("focusin",event=>{const node=event.target.closest?.("[data-trajectory-date]");if(node)showTrajectoryTooltip(node);});
document.addEventListener("focusout",event=>{if(event.target.closest?.("[data-trajectory-date]"))hideTrajectoryTooltip();});
window.addEventListener("scroll",hideTrajectoryTooltip,true);
window.addEventListener("resize",hideTrajectoryTooltip);
document.addEventListener("click", async event => {
  if(event.target.closest("[data-retry-projects]")){loadProjectsFromApi();return;}
  if(event.target.closest("[data-retry-project-detail]")){loadProjectDetailFromApi(selectedProjectId);return;}
  const searchResult = event.target.closest("[data-search-type]");
  if (searchResult) { openSearchResult(searchResult.dataset.searchType, searchResult.dataset.searchId); return; }
  if (event.target.closest("#marks-view-toggle")) {
    marksByProject = !marksByProject;
    renderMarks();
    return;
  }
  const managementLink = event.target.closest("[data-open-management]");
  if (managementLink) {
    const project = projectById(selectedProjectId);
    if (!project) return;
    if (!backendProjectIds.has(project.id)) {
      alert("这个项目尚未连接后端，暂时无法打开项目管理。");
      return;
    }
    managementLink.disabled = true;
    try {
      const freshProject = await window.LifeFlowApi.getProject(project.id);
      Object.assign(project, freshProject);
      if (!freshProject.management_id) {
        managementLink.hidden = true;
        alert("这个项目还没有项目管理页面关联，请先检查项目数据。");
        return;
      }
      openManagementProject(project.id);
    } catch (error) {
      alert(error.message || "读取项目管理关联失败，请稍后重试。");
    } finally {
      managementLink.disabled = false;
    }
    return;
  }
  const pageButton = event.target.closest("[data-page]");
  if (pageButton) { event.preventDefault(); showPage(pageButton.dataset.page); setMobileNavOpen(false); return; }
  const actionButton = event.target.closest("[data-action]");
  if (actionButton) {
    $("#item-menu").hidden=true;
    const rawAction=actionButton.dataset.action;
    if (rawAction === "new-timeline-mark") { openTimelineTagDialog(); return; }
    const action=rawAction.replace("new-", "");
    const actionProjectId = actionButton.dataset.projectId || (currentPage === "project-detail" ? selectedProjectId : null);
    openDialog(action, actionProjectId);
    return;
  }
  const createVersion=event.target.closest("[data-create-outline-version]");if(createVersion){const p=projectById(selectedProjectId);if(!p||p.archived_at)return;if(!backendProjectIds.has(p.id)){alert("项目尚未连接后端，暂时无法创建脉络版本。");return;}createVersion.disabled=true;window.LifeFlowApi.createProjectOutlineVersion(p.id).then(next=>{const row={version:next.version,content:next.content,created_at:next.created_at,updated_at:next.updated_at};p.outline_versions=[row,...ensureProjectOutlineVersions(p).filter(v=>v.version!==row.version)];p.current_outline_version=row.version;p.selected_outline_version=row.version;p.outline=row.content;renderProjectDetail();openOutlineEditor(p,row,true);}).catch(error=>alert(error.message||"创建脉络版本失败")).finally(()=>{createVersion.disabled=false;});return;}
  if(event.target.closest("[data-open-outline]")){const p=projectById(selectedProjectId);if(!p||p.archived_at)return;const v=ensureProjectOutlineVersions(p).find(v=>v.version===p.selected_outline_version)||selectedOutlineVersion(p);openOutlineEditor(p,v,v.version===p.current_outline_version);return;}
  if(event.target.closest("[data-edit-outline]")){const p=projectById(selectedProjectId);if(p)openOutlineEditor(p,selectedOutlineVersion(p),true);return;}
  const trajectoryNode=event.target.closest("[data-trajectory-date]");if(trajectoryNode){projectTrajectorySelectedDate=trajectoryNode.dataset.trajectoryDate;renderProjectDetail();return;}
  if(event.target.closest("[data-trajectory-close]")){projectTrajectorySelectedDate=null;renderProjectDetail();return;}
  const projectCalendarDate = event.target.closest("[data-project-calendar-date]");
  if (projectCalendarDate) {
    projectCalendarSelectedDate = projectCalendarDate.dataset.projectCalendarDate;
    renderProjectDetail();
    return;
  }
  const projectCalendarNav = event.target.closest("[data-project-calendar-prev], [data-project-calendar-next]");
  if (projectCalendarNav) {
    const [year, month] = projectCalendarMonth.split("-").map(Number);
    const delta = projectCalendarNav.hasAttribute("data-project-calendar-next") ? 1 : -1;
    const nextMonth = new Date(year, month - 1 + delta, 1);
    projectCalendarMonth = `${nextMonth.getFullYear()}-${String(nextMonth.getMonth() + 1).padStart(2, "0")}`;
    projectCalendarSelectedDate = `${projectCalendarMonth}-01`;
    renderProjectDetail();
    return;
  }
  const activityButton = event.target.closest("[data-activity]");
  if (activityButton) { openActivity(activityButton.dataset.activity, currentPage); return; }
  const markButton = event.target.closest("[data-mark]");
  if (markButton) { openMark(markButton.dataset.mark, currentPage); return; }
  const managementProjectButton = event.target.closest("[data-management-project]");
  if (managementProjectButton) {
    openManagementProject(managementProjectButton.dataset.managementProject);
    return;
  }
  const projectButton = event.target.closest("[data-project]");
  if (projectButton) { selectedProjectId = projectButton.dataset.project; projectDetailReturnPage = "projects"; showPage("project-detail"); return; }
  if (event.target.closest("[data-close]")) $("#record-dialog").close();
});
document.addEventListener("keydown", event => {
  if ((event.key === "Enter" || event.key === " ") && event.target.matches("[data-project][role=button], [data-activity][role=button], [data-mark][role=button]")) {
    event.preventDefault();
    event.target.click();
  }
});
function applyMarkdownAction(action){const ta=$("#outline-content");if(ta.readOnly)return;const s=ta.selectionStart,e=ta.selectionEnd,val=ta.value,sel=val.slice(s,e),ls=val.lastIndexOf("\n",s-1)+1,le=val.indexOf("\n",e)<0?val.length:val.indexOf("\n",e);let before="",after="";if(action==="bold"){before="**";after="**";}else if(action==="italic"){before="*";after="*";}else if(action==="code"){before="`";after="`";}else if(action==="link"){before="[";after="](https://)";}else{const prefix=action==="heading"?"## ":action==="ul"?"- ":action==="ol"?"1. ":"> ";const block=val.slice(ls,le).split("\n").map(line=>prefix+line.replace(/^(#{1,6}\s+|[-*+]\s+|\d+[.)]\s+|>\s?)/,"")).join("\n");ta.setRangeText(block,ls,le,"select");ta.focus();return;}ta.setRangeText(before+sel+after,s,e,"select");ta.focus();ta.setSelectionRange(s+before.length,s+before.length+sel.length);}
document.querySelectorAll("#outline-toolbar [data-md]").forEach(b=>b.addEventListener("click",()=>applyMarkdownAction(b.dataset.md)));
$("#outline-content").addEventListener("keydown",event=>{const mod=event.ctrlKey||event.metaKey,key=event.key.toLowerCase();if(mod&&["b","i","k"].includes(key)){event.preventDefault();applyMarkdownAction(({b:"bold",i:"italic",k:"link"})[key]);}else if(mod&&key==="s"){event.preventDefault();$("#outline-form").requestSubmit();}else if(event.key==="Tab"&&!event.shiftKey){event.preventDefault();event.target.setRangeText("  ",event.target.selectionStart,event.target.selectionEnd,"end");}});
$("#outline-content").addEventListener("input",()=>{$("#outline-live-preview").innerHTML=renderMarkdown($("#outline-content").value);});
$("#outline-preview-toggle").addEventListener("click",()=>{const ta=$("#outline-content"),pv=$("#outline-live-preview"),show=pv.hidden;pv.hidden=!show;ta.hidden=show;$("#outline-preview-toggle").textContent=show?"编辑":"预览";if(!show)ta.focus();});
$("#outline-form").addEventListener("submit",async event=>{
  event.preventDefault();
  const dialog=$("#outline-dialog"),project=projectById(dialog.dataset.projectId),version=Number(dialog.dataset.version);
  if(!project||project.archived_at)return;
  const selected=ensureProjectOutlineVersions(project).find(item=>item.version===version);
  if(!selected||version!==project.current_outline_version)return;
  const outline=$("#outline-content").value;
  if(backendProjectIds.has(project.id)){
    try{
      const updated=await window.LifeFlowApi.updateProjectOutlineVersion(project.id,version,outline);
      selected.content=updated.content;selected.updated_at=updated.updated_at;project.outline=updated.content;
      dialog.close();renderProjectDetail();
    }catch(error){alert(error.message||"项目脉络保存失败");}
    return;
  }
  alert("项目尚未从后端加载，无法保存脉络。请重新读取后再试。");
});
document.addEventListener("click",event=>{if(event.target.closest("[data-close-outline]"))$("#outline-dialog").close();});
$("#previous-day").addEventListener("click", () => { selectedDate = shiftDate(selectedDate, -1); persistPageState(); renderToday(); });
$("#next-day").addEventListener("click", () => { selectedDate = shiftDate(selectedDate, 1); persistPageState(); renderToday(); });
$("#jump-today").addEventListener("click", () => { selectedDate = today(); persistPageState(); renderToday(); });
$("#calendar-toggle").addEventListener("click", () => { const popover = $("#calendar-popover"); popover.hidden = !popover.hidden; });
$("#calendar-month-label").addEventListener("click", () => {
  const label = $("#calendar-month-label");
  const input = $("#calendar-month-input");
  label.hidden = true;
  input.hidden = false;
  input.value = calendarMonth;
  input.focus();
  input.select();
});
function applyCalendarMonth() {
  const input = $("#calendar-month-input");
  const match = input.value.trim().match(/^(\d{4})[-/.年](\d{1,2})月?$/);
  if (match) {
    const year = Number(match[1]);
    const month = Number(match[2]);
    if (year >= 1 && year <= 9999 && month >= 1 && month <= 12) {
      calendarMonth = `${String(year).padStart(4,"0")}-${String(month).padStart(2,"0")}`;
      renderCalendar();
    }
  }
  input.hidden = true;
  $("#calendar-month-label").hidden = false;
}
$("#calendar-month-input").addEventListener("keydown", event => {
  if (event.key === "Enter") { event.preventDefault(); applyCalendarMonth(); }
  if (event.key === "Escape") {
    event.preventDefault();
    $("#calendar-month-input").hidden = true;
    $("#calendar-month-label").hidden = false;
  }
});
$("#calendar-month-input").addEventListener("blur", applyCalendarMonth);
$("#calendar-prev").addEventListener("click", () => { const [y,m] = calendarMonth.split("-").map(Number); const d = new Date(y,m-2,1); calendarMonth = localDateString(d).slice(0,7); renderCalendar(); });
$("#calendar-next").addEventListener("click", () => { const [y,m] = calendarMonth.split("-").map(Number); const d = new Date(y,m,1); calendarMonth = localDateString(d).slice(0,7); renderCalendar(); });
$("#calendar-days").addEventListener("click", event => { const button = event.target.closest("[data-calendar-date]"); if (!button) return; selectedDate = button.dataset.calendarDate; calendarMonth = selectedDate.slice(0,7); $("#calendar-popover").hidden = true; persistPageState(); renderToday(); });
document.addEventListener("click", event => { if (!event.target.closest(".calendar-wrap")) $("#calendar-popover").hidden = true; });
$("#review-calendar-grid").addEventListener("click",event=>{const button=event.target.closest("[data-review-date]");if(!button)return;reviewSelectedDate=button.dataset.reviewDate;renderReviewCalendar();renderReviewSelectedDay();});
$("#review-selected-date").addEventListener("click",()=>{
  const picker=$("#review-selected-date-picker");
  try{if(typeof picker.showPicker==="function")picker.showPicker();else{picker.focus();picker.click();}}
  catch{picker.focus();picker.click();}
});
$("#review-selected-date-picker").addEventListener("change",event=>{
  if(!event.target.value)return;
  reviewSelectedDate=event.target.value;
  reviewCalendarYear=Number(reviewSelectedDate.slice(0,4));
  renderReviewCalendar();
  renderReviewSelectedDay();
});
$("#review-year-prev").addEventListener("click",()=>{reviewCalendarYear--;renderReviewCalendar();});
$("#review-year-next").addEventListener("click",()=>{reviewCalendarYear++;renderReviewCalendar();});
$("#review-week-prev").addEventListener("click",()=>{reviewWeekOffset--;renderReviewWeek();});
$("#review-week-next").addEventListener("click",()=>{reviewWeekOffset++;renderReviewWeek();});
$("#review-week-label").addEventListener("click",()=>{
  const picker=$("#review-week-picker");
  try{if(typeof picker.showPicker==="function")picker.showPicker();else{picker.focus();picker.click();}}
  catch{picker.focus();picker.click();}
});
$("#review-week-picker").addEventListener("change",event=>{
  const match=/^(\\d{4})-W(\\d{2})$/.exec(event.target.value);
  if(!match)return;
  const chosenMonday=getIsoWeekMonday(Number(match[1]),Number(match[2]));
  const current=parseLocalDate(today());
  const currentMonday=new Date(current.getFullYear(),current.getMonth(),current.getDate()-((current.getDay()+6)%7));
  reviewWeekOffset=Math.round((chosenMonday-currentMonday)/604800000);
  renderReviewWeek();
});
$("#activity-back").addEventListener("click", () => showPage(activityReturnPage));
$("#mark-back").addEventListener("click", () => showPage(markReturnPage));
$("#today-label").textContent = new Date().toLocaleDateString("zh-CN", {year:"numeric",month:"long",day:"numeric",weekday:"long"});
showPage(currentPage);

// Collapsible left navigation on narrow screens.
const mobileMenuToggle = document.getElementById("mobile-menu-toggle");
const mobileNavBackdrop = document.getElementById("mobile-nav-backdrop");
function setMobileNavOpen(open) {
  document.body.classList.toggle("mobile-nav-open", open);
  mobileMenuToggle?.setAttribute("aria-expanded", String(open));
  mobileMenuToggle?.setAttribute("aria-label", open ? "关闭导航菜单" : "打开导航菜单");
}
mobileMenuToggle?.addEventListener("click", () => {
  setMobileNavOpen(!document.body.classList.contains("mobile-nav-open"));
});
mobileNavBackdrop?.addEventListener("click", () => setMobileNavOpen(false));
window.addEventListener("keydown", event => {
  if (event.key === "Escape") setMobileNavOpen(false);
});

// Mobile edge-swipe navigation: start at the left edge and move right.
let swipeBackStart = null;
const swipeBackEdgeWidth = 36;
const swipeBackThreshold = 80;
window.addEventListener("touchstart", event => {
  if (event.touches.length !== 1 || pageHistoryIndex < 1) {
    swipeBackStart = null;
    return;
  }
  if (document.querySelector("dialog[open]") || document.body.classList.contains("mobile-nav-open")) {
    swipeBackStart = null;
    return;
  }
  const target = event.target;
  if (target instanceof Element && target.closest("input, textarea, select, [contenteditable='true'], .horizontal-scroll, [data-no-swipe-back]")) {
    swipeBackStart = null;
    return;
  }
  const touch = event.touches[0];
  if (touch.clientX > swipeBackEdgeWidth) {
    swipeBackStart = null;
    return;
  }
  swipeBackStart = {x:touch.clientX,y:touch.clientY};
}, {passive:true});
window.addEventListener("touchmove", event => {
  if (!swipeBackStart || event.touches.length !== 1) return;
  const touch = event.touches[0];
  const dx = touch.clientX - swipeBackStart.x;
  const dy = touch.clientY - swipeBackStart.y;
  if (Math.abs(dy) > Math.abs(dx) * 1.1) swipeBackStart = null;
}, {passive:true});
window.addEventListener("touchend", event => {
  if (!swipeBackStart || pageHistoryIndex < 1) {
    swipeBackStart = null;
    return;
  }
  const touch = event.changedTouches[0];
  const dx = touch.clientX - swipeBackStart.x;
  const dy = touch.clientY - swipeBackStart.y;
  swipeBackStart = null;
  if (dx >= swipeBackThreshold && dx > Math.abs(dy) * 1.3) history.back();
}, {passive:true});
window.addEventListener("touchcancel", () => { swipeBackStart = null; }, {passive:true});
