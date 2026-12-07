# Etapa N — <nume>

**Stare:** <NEPORNITA | ACTIVA | AMANATA | INCHEIATA | ABANDONATA>
**Branch:** <branch>
**Deschisa:** <data> · **Incheiata:** —

> Se copiaza la pornirea unei etape: `cp etape/SABLON.md etape/0N-nume.md`.
> Exact o etapa poate fi ACTIVA — poarta verifica. Stari posibile:
> `NEPORNITA`, `ACTIVA`, `AMANATA`, `INCHEIATA`, `ABANDONATA`.
> La incheiere: `Stare: INCHEIATA`, data, si se completeaza ultima sectiune.
> `AMANATA` e pentru o etapa inceputa si pusa pe pauza (asteapta un raspuns,
> sau lucrul s-a mutat): cere o linie `**Amanata:** <de ce si ce o
> reporneste>` imediat sub stare — poarta verifica. Nu se minte `INCHEIATA`
> ca sa se poata deschide alta etapa.

## Scop

Una sau doua propozitii. Ce e adevarat la final si nu e adevarat acum.

## Criterii de terminare

Se scriu **inainte** de a incepe lucrul, altfel „gata" aluneca. Verificabile,
nu impresii. Bifa se pune doar cand criteriul e verificat, nu cand pare facut.

- [ ] ...
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

Planul, in ordine. Se poate schimba pe drum — daca se schimba, se noteaza in
jurnalul de lucru de ce.

1. ...

## Jurnal de lucru

Append. Data, ce s-a facut, ce a iesit altfel decat se astepta. Scurt — e
pentru cineva care reia lucrul peste doua saptamani sau de pe alt cont.

- **<data>** ...

## Ce a iesit altfel decat planul

Se completeaza la incheiere. Partea cea mai utila din tot fisierul: aici se
vede unde a fost gresita presupunerea initiala. Daca e o decizie, intra si in
`JURNAL.md`.
