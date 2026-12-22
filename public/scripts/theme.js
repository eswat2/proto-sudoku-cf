// Light / system / dark toggle from the house style. The pre-paint half is
// inline in each page's <head> so the theme is set before first render.
(function(){
  var root=document.documentElement, opts=document.querySelectorAll(".theme-opt");
  function mark(c){opts.forEach(function(b){b.setAttribute("aria-pressed",String(b.dataset.choice===c))})}
  var cur="auto";try{cur=localStorage.getItem("eswat2-theme")||"auto"}catch(e){}
  mark(cur);
  opts.forEach(function(b){b.addEventListener("click",function(){
    var c=b.dataset.choice;
    if(c==="auto")root.removeAttribute("data-theme");else root.setAttribute("data-theme",c);
    try{if(c==="auto")localStorage.removeItem("eswat2-theme");else localStorage.setItem("eswat2-theme",c)}catch(e){}
    mark(c);
  })});
})();
