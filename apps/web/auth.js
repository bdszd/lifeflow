    (() => {
      const gate = document.getElementById("auth-gate");
      const title = document.getElementById("auth-gate-title");
      const message = document.getElementById("auth-gate-message");
      const form = document.getElementById("auth-login-form");
      const error = document.getElementById("auth-login-error");
      const submit = document.getElementById("auth-login-submit");
      const shell = document.querySelector(".app-shell");
      let appLoaded = false;

      const showGate = (heading, detail, allowLogin = false) => {
        title.textContent = heading;
        message.textContent = detail;
        form.hidden = !allowLogin;
        gate.hidden = false;
      };

      const loadApp = () => {
        if (appLoaded) return;
        appLoaded = true;
        gate.hidden = true;
        shell.hidden = false;
        const script = document.createElement("script");
        script.src = "./app.js?v=20261226-weekly-project-duration-selector";
        script.onerror = () => {
          appLoaded = false;
          shell.hidden = true;
          showGate("页面加载失败", "LifeFlow 主界面暂时无法加载，请刷新后重试。", true);
        };
        document.body.appendChild(script);
      };

      document.getElementById("auth-logout").addEventListener("click", async () => {
        const logoutButton = document.getElementById("auth-logout");
        logoutButton.disabled = true;
        try {
          await window.LifeFlowApi.logout();
          shell.hidden = true;
          form.reset();
          error.textContent = "";
          showGate("已退出登录", "再次登录后继续使用 LifeFlow。", true);
        } catch (cause) {
          console.warn("退出请求失败，当前会话可能仍然有效。", cause);
          alert("退出登录请求未完成，当前会话可能仍然有效。请检查网络后重试。");
        } finally {
          logoutButton.disabled = false;
        }
      });

      window.addEventListener("lifeflow:auth-required", () => {
        shell.hidden = true;
        form.reset();
        error.textContent = "";
        showGate("登录状态已失效", "请重新登录后继续使用 LifeFlow。", true);
      });

      form.addEventListener("submit", async event => {
        event.preventDefault();
        if (submit.disabled) return;
        const username = document.getElementById("auth-username").value.trim();
        const passwordInput = document.getElementById("auth-password");
        submit.disabled = true;
        submit.textContent = "正在登录…";
        error.textContent = "";
        try {
          await window.LifeFlowApi.login(username, passwordInput.value);
          const valid = await window.LifeFlowApi.validateSession();
          if (!valid) throw new Error("登录后会话验证失败，请重试。");
          form.reset();
          loadApp();
        } catch (cause) {
          passwordInput.value = "";
          error.textContent = cause.code === "login_rate_limited" && Number.isFinite(cause.retryAfterSeconds)
            ? `登录尝试次数已达到限制，请约 ${Math.ceil(cause.retryAfterSeconds / 60)} 分钟后再试。`
            : cause.status === 429
              ? "登录验证服务暂时繁忙，请稍后重试。"
              : cause.status === 401
                ? "账户或密码不正确。"
                : cause.message || "登录失败，请检查网络后重试。";
        } finally {
          submit.disabled = false;
          submit.textContent = "登录";
        }
      });

      window.LifeFlowApi.validateSession().then(valid => {
        if (valid) {
          loadApp();
          return;
        }
        showGate("欢迎回来", "登录后继续记录你的项目与日常。", true);
      }).catch(cause => {
        showGate("暂时无法验证身份", cause.message || "请检查网络和 API 服务后重试。");
      });
    })();
