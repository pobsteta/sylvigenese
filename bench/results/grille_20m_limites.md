# Limites des mesures à 20 m (mission 210, 09/12/2026)

- **Mémoire de `simulate`, estimée contre résidente.** Mesurée une fois, sur le jeu fictif à 20 m, 100 ans
  (`grille_20m_memoire_simulate.csv`) : estimation maximale 147,6 Mo, pic résident 430,9 Mo (−65,7 %). Le critère
  « moins de 10 % » ne se juge pas à 2 500 cellules (le socle du processus domine). **Limite assumée par Pascal
  (09/12/2026)** : on se contente de cette mesure pour l'instant ; la mesure à taille réelle attend une zone réelle
  jusqu'à `simulate`.
- **Zones réelles au-delà de `prepare`.** Deux blocages à `trees`, étrangers à la grille, confiés à des missions à part :
  Couchey (0 arbre détecté sur le MNH entier, 116 millions de cellules sans valeur sur 364 millions ; `detect_trees` sur un
  extrait de 250 m en trouve 1 007) ; Marsannay (essence 54 sans coefficient d'allométrie pour `etage_b`, 514 arbres ; l'emprunt
  54 vers 52 est une décision de Pascal propre à la config de Couchey).
