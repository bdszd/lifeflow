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

  async function listActivitiesForDate(date) {
    const [year, month, day] = date.split("-").map(Number);
    const start = new Date(year, month - 1, day, 0, 0, 0, 0);
    const nextDay = new Date(year, month - 1, day + 1, 0, 0, 0, 0);
    const end = new Date(nextDay.getTime() - 1);
    return listAll("/api/activities", {from:start.toISOString(), to:end.toISOString()});
  }

  async function listProjects() {
    return listAll("/api/projects", {include_archived:"true"});
  }

  async function createActivity(input) {
    const payload = await request("/api/activities", {method:"POST", body:JSON.stringify(input)});
    return payload.data;
  }

  window.LifeFlowApi = {listActivitiesForDate, listProjects, createActivity};
})();
