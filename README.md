# vasttrafik-cli
Västtrafik Avgångstavla och Reseplanerare i Terminalen

## Installation:
Skapa ett konto på https://developer.vasttrafik.se/, skapa en applikation, och kopiera Autentiseringsnyckel.

```bash
git clone https://github.com/nikerl/vasttrafik-cli.git

cargo build --release
```

Skapa en `.env` fil i samma map som du lade executabeln
```
AUTH_KEY=<Autentiseringsnyckel>
```

## Användning
Ange en hållplats för att se avgångar därifrån, ange två hållplater för att söka resor däremellan. 

Följande argument kan användas, separat eller i kombination:
- --linje (-l): bestämmer viliken lije som viasa (avgångar)
- --plat (-p): bestämmer vilken platform som visas (avgångar)
- --gräns (-g): bestämmer antal resultat som visas (resor, avgångar)
- --tid (-t): bestämmer avgångstiden för resor (resor)

Exempel:
```bash
vasttrafik-cli chalmers
vasttrafik-cli skf lindholmen
vasttrafik-cli skf lindholmen --tid 17:15
vasttrafik-cli brunnspakrken --gräns 5
vasttrafik-cli brunnspakrken --linje 8
vasttrafik-cli brunnspakrken --plat c1
```


