// The pre-paint half of the theme toggle: sets the saved theme before first
// render. A file, not an inline script, because this site's CSP has
// script-src 'self'. Load it in <head>, without defer.
(function(){try{var s=localStorage.getItem("eswat2-theme");if(s==="light"||s==="dark")document.documentElement.setAttribute("data-theme",s)}catch(e){}})();
