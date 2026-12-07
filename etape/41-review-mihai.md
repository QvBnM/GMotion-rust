# Etapa 41 — Lista de probleme din review (2026-12-07)

**Stare:** ACTIVA
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-12-07 · **Incheiata:** —

## Scop

Lista de probleme stransa de Mihai dupa o sesiune de folosire a aplicatiei
(`Probleme_noi.docx`): bug-uri, UX, vizual si performanta. La final: prima
apasare pe Compara intra in ecran, o sesiune deja pornita nu se mai dubleaza,
compararea offline e un ecran cu sesiunile ei in bara, log-ul se vede si se
filtreaza din bara, tema Light are paleta ei, iar bara de titlu e a noastra.

## Criterii de terminare

Grupate ca in plan: bug-uri blocante, UX, diagnostic, vizual, performanta.

**Bug-uri**

- [ ] prima apasare pe „Compara" intra in ecranul de rezultate, fara a doua
      apasare; test care reproduce drumul (click -> rulare -> ecran) si cade
      pe codul de azi.
- [ ] niciun buton taiat sau acoperit la 1366x768, 1440x900 si 1920x1080, pe
      toate ecranele, in amandoua temele; verificat cu `masura_ui` (nu „pare
      bine" pe o captura).
- [ ] o zona care are deja o sesiune pornita e marcata in bara, iar clicul pe
      ea intra in sesiunea existenta; nu porneste alta.

**UX**

- [ ] compararea offline e un ecran al ei (`EcranShell` propriu), nu un panou
      peste conectare.
- [ ] o comparare offline se salveaza ca sesiune, se redenumeste din bara, si
      sesiunile se stivuiesc sub zona lor.
- [ ] bara laterala porneste stransa in Editor si Deploy, lata in rest;
      alegerea manuala pe un ecran se tine minte cat tine sesiunea.
- [ ] randul de legaturi din dreapta-sus nu mai exista; ce era doar acolo
      („Open a snapshot") are locul lui in bara.

**Diagnostic**

- [ ] panou de log in bara: nivel (info / atentie / eroare), ora, sursa,
      mesaj; filtru pe nivel, copiere si export intr-un fisier.
- [ ] log-ul de jos de pe ecranul de conectare s-a scos (nu in doua locuri).

**Vizual**

- [ ] paleta `LUMINOS` refacuta ca paleta proprie, nu inversul celei
      intunecate: contrast verificat pe toate perechile text/fundal, stari
      hover / activ / apasat si contururi distincte; testul de contrast
      existent trece pe valorile noi.
- [ ] culorile scrise de mana in `.slint` (umbre, voaluri, `Sapat`) mutate in
      paleta; verificare in poarta ca `.slint` nu mai contine culori literale.
- [ ] globul din marca se distinge la 24 px si la 160 px, in amandoua temele.
- [ ] ecranul de incarcare se vede cel putin 900 ms, oricat de repede ar
      porni aplicatia; se sare in continuare cu o tasta sau un clic.
- [ ] bara de titlu proprie, in tema, cu minimize / maximize / close; probata
      pe Windows de Mihai (tragere, dublu clic, snap, redimensionare).

**Performanta**

- [ ] masuratoare inainte / dupa cu `masura_ui` si `--fps`, scrisa in etapa;
      niciun cadru peste 16 ms in derularea listei si in clicul din editor, pe
      instantaneul mare.

**Comune**

- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. bug-urile blocante (prima apasare, butoane, sesiune existenta);
2. UX: ecranul offline cu sesiunile lui, bara laterala, duplicatele;
3. panoul de log;
4. vizual: paleta Light, globul, incarcarea, bara de titlu;
5. performanta, masurata la capat (pasii de mai sus schimba ce se deseneaza).

## Jurnal de lucru

- **2026-12-07** Deschisa. Inainte: branch-ul sesiunii era cu 45 de commit-uri
  in urma varfului; adus pe varf si pus `main` ca oglinda automata a lui
  (`main-la-zi.yml`), ca sa nu se mai lucreze pe o versiune veche. Etapa 40
  amanata (asteapta raspunsurile lui Mihai), si starea `AMANATA` adaugata in
  poarta pentru cazul asta.
  Raspunsurile lui Mihai la deschidere: bara stransa doar in Editor si Deploy;
  log-ul ca sertar in bara, cel vechi dispare; bara de titlu proprie;
  `gmotion.exe` ramane cum e, doar se explica.

## Ce a iesit altfel decat planul

(se completeaza la incheiere)
