// Bouton « Copier » : caché sans script ou sans accès au presse-papiers.
if (navigator.clipboard) {
  document.querySelectorAll('[data-copier]').forEach((bouton) => {
    bouton.hidden = false;
    bouton.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(bouton.previousElementSibling.textContent);
        bouton.textContent = 'Copié';
      } catch {
        bouton.textContent = 'Échec';
      }
      setTimeout(() => { bouton.textContent = 'Copier'; }, 2000);
    });
  });
}
