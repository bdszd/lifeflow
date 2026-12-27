(() => {
  const configuredBase = (window.LIFEFLOW_API_BASE || "").trim();
  const isLocalDevelopment = ["localhost", "127.0.0.1"].includes(window.location.hostname);
  const baseUrl = (configuredBase || (isLocalDevelopment ? `http://${window.location.hostname}:8080` : window.location.origin)).replace(/\/$/, "");
  const notifyAuthRequired = () => window.dispatchEvent(new CustomEvent("lifeflow:auth-required"));

  async function request(path, options = {}) {
    if (!baseUrl) {
      const error = new Error("LifeFlow 云端 API 尚未配置，请稍后再试。");
      error.code = "API_NOT_CONFIGURED";
      throw error;
    }
    let response;
    try {
      response = await fetch(`${baseUrl}${path}`, {
        ...options,
        credentials: "include",
        headers: {
          Accept: "application/json",
          ...(options.body ? {"Content-Type":"application/json"} : {}),
          ...(options.headers || {})
        }
      });
    } catch (cause) {
      const error = new Error("暂时无法连接 LifeFlow 服务，请检查网络或稍后重试。");
      error.cause = cause;
      throw error;
    }
    const payload = await response.json().catch(() => null);
    if (response.status === 401 && path !== "/api/auth/login") {
      notifyAuthRequired();
    }
    if (!response.ok) {
      const error = new Error(payload?.error?.message || `API 请求失败（HTTP ${response.status}）`);
      error.status = response.status;
      const retryAfter = response.headers.get("Retry-After");
      if (retryAfter && /^\d+$/.test(retryAfter)) error.retryAfterSeconds = Number(retryAfter);
      error.code = payload?.error?.code;
      throw error;
    }
    return payload;
  }

  async function login(username, password) {
    return request("/api/auth/login", {method:"POST", body:JSON.stringify({username, password})});
  }

  async function getCurrentUser() {
    return request("/api/auth/me");
  }

  async function validateSession() {
    try {
      await getCurrentUser();
      return true;
    } catch (error) {
      if (error.status === 401) return false;
      throw error;
    }
  }

  async function logout() {
    await request("/api/auth/logout", {method:"POST"});
  }

  async function changePassword(current_password, new_password) {
    await request("/api/auth/password", {method:"PUT", body:JSON.stringify({current_password, new_password})});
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

  async function listActivities() { return listAll("/api/activities"); }
  async function listActivitiesForDate(date) {
    const [year, month, day] = date.split("-").map(Number);
    const start = new Date(year, month - 1, day, 0, 0, 0, 0);
    const nextDay = new Date(year, month - 1, day + 1, 0, 0, 0, 0);
    return listAll("/api/activities", {from:start.toISOString(), to:nextDay.toISOString()});
  }
  async function listProjects(includeArchived = true) { return listAll("/api/projects", includeArchived ? {include_archived:"true"} : {}); }
  async function listTags() { return listAll("/api/projects/tags"); }
  async function createTag(name) { const payload = await request("/api/projects/tags", {method:"POST", body:JSON.stringify({name})}); return payload.data; }
  async function deleteTag(id) { await request(`/api/projects/tags/${encodeURIComponent(id)}`, {method:"DELETE"}); }
  async function reorderProjects(projectIds) { await request("/api/projects/reorder", {method:"PUT", body:JSON.stringify({project_ids:projectIds})}); }
  async function listProjectOutlineVersions(id) { return listAll(`/api/projects/${encodeURIComponent(id)}/outline-versions`); }
  async function createProjectOutlineVersion(id) { const payload = await request(`/api/projects/${encodeURIComponent(id)}/outline-versions`, {method:"POST"}); return payload.data; }
  async function updateProjectOutlineVersion(id, version, content) {
    const payload = await request(`/api/projects/${encodeURIComponent(id)}/outline-versions/${version}`, {method:"PUT", body:JSON.stringify({content})});
    return payload.data;
  }
  async function getProject(id) { const payload = await request(`/api/projects/${encodeURIComponent(id)}`); return payload.data; }
  async function createProject(input) { const payload = await request("/api/projects", {method:"POST", body:JSON.stringify(input)}); return payload.data; }
  async function updateProject(id, input) { const payload = await request(`/api/projects/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)}); return payload.data; }
  async function archiveProject(id) { const payload = await request(`/api/projects/${encodeURIComponent(id)}/archive`, {method:"POST"}); return payload.data; }
  async function restoreProject(id) { const payload = await request(`/api/projects/${encodeURIComponent(id)}/restore`, {method:"POST"}); return payload.data; }
  async function listActivitiesForProject(id) { return listAll("/api/activities", {project_id:id}); }
  async function listMarks() { return listAll("/api/marks"); }
  async function listMarksForProject(id) { return listAll("/api/marks", {project_id:id}); }
  async function listDeletedActivities() { return listAll("/api/activities", {include_deleted:"true"}); }
  async function listDeletedMarks() { return listAll("/api/marks", {include_deleted:"true"}); }
  async function createMark(input) { const payload = await request("/api/marks", {method:"POST", body:JSON.stringify(input)}); return payload.data; }
  async function updateMark(id, input) { const payload = await request(`/api/marks/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)}); return payload.data; }
  async function deleteMark(id) { const payload = await request(`/api/marks/${encodeURIComponent(id)}`, {method:"DELETE"}); return payload.data; }
  async function restoreMark(id) { const payload = await request(`/api/marks/${encodeURIComponent(id)}/restore`, {method:"POST"}); return payload.data; }
  async function deleteActivity(id) { const payload = await request(`/api/activities/${encodeURIComponent(id)}`, {method:"DELETE"}); return payload.data; }
  async function restoreActivity(id) { const payload = await request(`/api/activities/${encodeURIComponent(id)}/restore`, {method:"POST"}); return payload.data; }
  async function getActivity(id) { const payload = await request(`/api/activities/${encodeURIComponent(id)}`); return payload.data; }
  async function updateActivity(id, input) { const payload = await request(`/api/activities/${encodeURIComponent(id)}`, {method:"PUT", body:JSON.stringify(input)}); return payload.data; }
  async function createActivity(input) { const payload = await request("/api/activities", {method:"POST", body:JSON.stringify(input)}); return payload.data; }


  async function listTimelineTagsForDate(date) {
    const [year, month, day] = date.split("-").map(Number);
    const from = new Date(year, month - 1, day, 0, 0, 0, 0);
    const to = new Date(year, month - 1, day + 1, 0, 0, 0, 0);
    return listAll("/api/timeline-tags", {from:from.toISOString(),to:to.toISOString()});
  }
  async function createTimelineTag(input) { const payload = await request("/api/timeline-tags", {method:"POST",body:JSON.stringify(input)}); return payload.data; }
  async function updateTimelineTag(id,input) { const payload = await request(`/api/timeline-tags/${encodeURIComponent(id)}`, {method:"PUT",body:JSON.stringify(input)}); return payload.data; }
  async function deleteTimelineTag(id) { await request(`/api/timeline-tags/${encodeURIComponent(id)}`, {method:"DELETE"}); }

  async function getManagementDay(managementId, projectId, date) {
    const payload = await request(`/api/management/managements/${encodeURIComponent(managementId)}/projects/${encodeURIComponent(projectId)}/days/${encodeURIComponent(date)}`);
    return payload.data;
  }
  async function listManagementDays(managementId, projectId) {
    return listAll(`/api/management/managements/${encodeURIComponent(managementId)}/projects/${encodeURIComponent(projectId)}/days`);
  }
  async function saveManagementDay(managementId, projectId, date, input) {
    const payload = await request(`/api/management/managements/${encodeURIComponent(managementId)}/projects/${encodeURIComponent(projectId)}/days/${encodeURIComponent(date)}`, {
      method:"PUT",
      body:JSON.stringify({expected_updated_at:input.remoteUpdatedAt || null, note:input.note || "", elements:Array.isArray(input.entries) ? input.entries : [], summary:input.summary || ""})
    });
    return payload.data;
  }

  window.LifeFlowApi = {getManagementDay, listManagementDays, saveManagementDay, login, getCurrentUser, validateSession, logout, changePassword, listActivities, listActivitiesForDate, listTimelineTagsForDate, createTimelineTag, updateTimelineTag, deleteTimelineTag, listProjects, listTags, createTag, deleteTag, reorderProjects, getProject, listProjectOutlineVersions, createProjectOutlineVersion, updateProjectOutlineVersion, createProject, updateProject, archiveProject, restoreProject, listActivitiesForProject, listMarks, listMarksForProject, getActivity, updateActivity, createActivity, listDeletedActivities, listDeletedMarks, createMark, updateMark, deleteMark, restoreMark, deleteActivity, restoreActivity};
})();
