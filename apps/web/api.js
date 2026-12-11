(() => {
  const configuredBase = window.LIFEFLOW_API_BASE || "http://127.0.0.1:8080";
  const baseUrl = configuredBase.endsWith("/") ? configuredBase.slice(0, -1) : configuredBase;

  async function request(path, options = {}) {
    const response = await fetch(`${baseUrl}${path}`, {
      ...options,
      headers: {
        Accept: "application/json",
        ...(options.body ? {"Content-Type":"application/json"} : {}),
        ...(options.headers || {})
      }
    });
    const payload = await response.json().catch(() => null);
    if (!response.ok) throw new Error(payload?.error?.message || `API 请求失败（HTTP ${response.status}）`);
    return payload;
  }

  async function listAll(path, params = {}) {
    const rows = [];
    const limit = 100;
    let offset = 0;
    while (true) {
      const query = new URLSearchParams({...params, limit:String(limit), offset:String(offset)});
      const payload = await request(`${path}?${query.toString()}`);
      const page = Array.isArray(payload?.data) ? payload.data : [];
      rows.push(...page);
      if (page.length < limit) break;
      offset += page.length;
    }
    return rows;
  }

  async function listActivities() {
    return listAll("/api/activities");
  }

  async function listActivitiesForDate(date) {
    const [year, month, day] = date.split("-").map(Number);
    const start = new Date(year, month - 1, day, 0, 0, 0, 0);
    const nextDay = new Date(year, month - 1, day + 1, 0, 0, 0, 0);
    return listAll("/api/activities", {from:start.toISOString(), to:nextDay.toISOString()});
  }

  async function listProjects(includeArchived = true) {
    return listAll("/api/projects", includeArchived ? {include_archived:"true"} : {});
  }

  async function listProjectOutlineVersions(id) {
    return listAll(`/api/projects/${encodeURIComponent(id)}/outline-versions`);
  }

  async function createProjectOutlineVersion(id) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}/outline-versions`, {method:"POST"});
    return payload.data;
  }

  async function updateProjectOutlineVersion(id, version, content) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}/outline-versions/${version}`, {
      method:"PUT",
      body:JSON.stringify({content})
    });
    return payload.data;
  }

  async function getProject(id) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}`);
    return payload.data;
  }

  async function createProject(input) {
    const payload = await request("/api/projects", {method:"POST", body:JSON.stringify(input)});
    return payload.data;
  }

  async function updateProject(id, input) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)});
    return payload.data;
  }

  async function archiveProject(id) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}/archive`, {method:"POST"});
    return payload.data;
  }

  async function restoreProject(id) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}/restore`, {method:"POST"});
    return payload.data;
  }

  async function listActivitiesForProject(id) {
    return listAll("/api/activities", {project_id:id});
  }

  async function listMarks() {
    return listAll("/api/marks");
  }

  async function listMarksForProject(id) {
    return listAll("/api/marks", {project_id:id});
  }

  async function listDeletedActivities() {
    return listAll("/api/activities", {include_deleted:"true"});
  }
  async function listDeletedMarks() {
    return listAll("/api/marks", {include_deleted:"true"});
  }
  async function createMark(input) {
    const payload = await request("/api/marks", {method:"POST", body:JSON.stringify(input)});
    return payload.data;
  }

  async function updateMark(id, input) {
    const payload = await request(`/api/marks/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)});
    return payload.data;
  }

  async function deleteMark(id) {
    const payload = await request(`/api/marks/${encodeURIComponent(id)}`, {method:"DELETE"});
    return payload.data;
  }
  async function restoreMark(id) {
    const payload = await request(`/api/marks/${encodeURIComponent(id)}/restore`, {method:"POST"});
    return payload.data;
  }
  async function deleteActivity(id) {
    const payload = await request(`/api/activities/${encodeURIComponent(id)}`, {method:"DELETE"});
    return payload.data;
  }
  async function restoreActivity(id) {
    const payload = await request(`/api/activities/${encodeURIComponent(id)}/restore`, {method:"POST"});
    return payload.data;
  }
  async function getActivity(id) {
    const payload = await request(`/api/activities/${encodeURIComponent(id)}`);
    return payload.data;
  }
  async function updateActivity(id, input) {
    const payload = await request(`/api/activities/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)});
    return payload.data;
  }

  async function createActivity(input) {
    const payload = await request("/api/activities", {method:"POST", body:JSON.stringify(input)});
    return payload.data;
  }

  window.LifeFlowApi = {listActivities, listActivitiesForDate, listProjects, getProject, listProjectOutlineVersions, createProjectOutlineVersion, updateProjectOutlineVersion, createProject, updateProject, archiveProject, restoreProject, listActivitiesForProject, listMarks, listMarksForProject, getActivity, updateActivity, createActivity, listDeletedActivities, listDeletedMarks, createMark, updateMark, deleteMark, restoreMark, deleteActivity, restoreActivity};
})();
