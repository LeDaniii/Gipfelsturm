// Ohne JavaScript bleiben die Bilder, der Trailer und beide Streckenlisten zugänglich.
const thumbnails = document.querySelector('#thumbnails');
const figures = [...document.querySelectorAll('#shots figure')];
const viewer = document.querySelector('#viewer');
const title = document.querySelector('#media-title');
const arrows = document.querySelector('#arrows');
const photo = viewer.querySelector('img');
const video = viewer.querySelector('video');
const trailer = document.querySelector('#trailer');
const clip = document.querySelector('#kurvenclip');
const trailerPoster = video.poster;
let active = 0;

function pictureTitle(figure) {
  return figure.querySelector('figcaption span').textContent + ' – ' + figure.querySelector('h2').textContent;
}

function showPicture(index) {
  active = (index + figures.length) % figures.length;
  figures.forEach((figure, position) => {
    figure.hidden = position !== active;
    thumbnails.children[position].setAttribute('aria-pressed', position === active);
  });
  const image = figures[active].querySelector('img');
  photo.src = image.src;
  photo.alt = image.alt;
  title.textContent = pictureTitle(figures[active]);
}

function openViewer(asVideo, link = trailer) {
  photo.hidden = asVideo;
  arrows.hidden = asVideo;
  video.hidden = !asVideo;
  if (asVideo) {
    title.textContent = link === clip ? 'Wengen, Bormio und Kvitfjell' : 'Gameplay-Trailer';
    video.poster = link === clip ? clip.closest('figure').querySelector('img').src : trailerPoster;
    if (video.src !== link.href) video.src = link.href;
  }
  viewer.showModal();
  if (asVideo) video.play().catch(() => { /* Wiedergabe über die Videosteuerung starten. */ });
}

function mediaLink(link, handleClick) {
  if (!viewer.showModal) return;
  link.addEventListener('click', event => {
    if (event.ctrlKey || event.shiftKey || event.altKey || event.metaKey || event.button) return;
    event.preventDefault();
    handleClick();
  });
}

figures.forEach((figure, index) => {
  const button = document.createElement('button');
  const preview = figure.querySelector('img').cloneNode();
  preview.alt = '';
  button.type = 'button';
  button.setAttribute('aria-label', pictureTitle(figure));
  button.setAttribute('aria-controls', 'shots');
  button.append(preview);
  button.addEventListener('click', () => showPicture(index));
  thumbnails.append(button);
  mediaLink(figure.querySelector('a'), () => {
    showPicture(index);
    openViewer(false);
  });
});
showPicture(0);
thumbnails.hidden = false;
document.querySelector('.gallery').classList.add('ready');

function navigate(event) {
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
  if (event.altKey || event.metaKey || (viewer.open && !video.hidden)) return;
  event.preventDefault();
  showPicture(active + (event.key === 'ArrowLeft' ? -1 : 1));
  if (!viewer.open) thumbnails.children[active].focus();
}
thumbnails.addEventListener('keydown', navigate);
viewer.addEventListener('keydown', navigate);
arrows.children[0].addEventListener('click', () => showPicture(active - 1));
arrows.children[1].addEventListener('click', () => showPicture(active + 1));
viewer.querySelector('.toolbar > button').addEventListener('click', () => viewer.close());
viewer.addEventListener('click', event => {
  if (event.target === viewer) viewer.close();
});
viewer.addEventListener('close', () => {
  video.pause();
  if (location.hash === '#trailer') history.replaceState(null, '', location.href.split('#')[0]);
});
mediaLink(clip, () => openViewer(true, clip));
mediaLink(trailer, () => {
  video.muted = false;
  openViewer(true);
});

const discipline = document.querySelector('#discipline');
function showDiscipline(name) {
  for (const button of discipline.children) {
    const id = button.getAttribute('aria-controls');
    button.setAttribute('aria-pressed', id === name);
    document.getElementById(id).hidden = id !== name;
  }
}
for (const button of discipline.children) {
  button.addEventListener('click', () => {
    const name = button.getAttribute('aria-controls');
    showDiscipline(name);
    history.replaceState(null, '', '#' + name);
  });
}
showDiscipline(location.hash === '#abfahrt' ? 'abfahrt' : 'slalom');
discipline.hidden = false;

function followLink() {
  if (location.hash === '#duell') {
    const duel = document.getElementById('duell');
    duel.open = true;
    duel.scrollIntoView({block: 'center'});
  } else if (location.hash === '#slalom' || location.hash === '#abfahrt') {
    showDiscipline(location.hash.slice(1));
    document.querySelector('#strecken').scrollIntoView();
  } else if (location.hash === '#trailer' && viewer.showModal && !viewer.open) {
    openViewer(true);
  }
}
window.addEventListener('hashchange', followLink);
document.querySelector('a[href="#duell"]').addEventListener('click', () => {
  document.getElementById('duell').open = true;
});
followLink();
