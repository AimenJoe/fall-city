const choices = document.querySelector('.choices');
const stops = [...choices.querySelectorAll('button')];
function select(stop) {
  for (const button of stops) {
    button.setAttribute('aria-pressed', String(button === stop));
    document.getElementById(button.getAttribute('aria-controls')).hidden = button !== stop;
  }
}
for (const button of stops) button.addEventListener('click', () => select(button));
select(stops[0]);
choices.hidden = false;
