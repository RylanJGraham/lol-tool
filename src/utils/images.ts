export function getChampionIconUrl(championId: number): string {
  if (!championId || championId <= 0) {
    return 'https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/profile-icons/0.jpg';
  }
  // Community Dragon provides champion squares by ID
  return `https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/champions/${championId}/square.png`;
}

export function getItemIconUrl(itemId: number, patch: string): string {
  if (itemId <= 0) return '';
  const ddragonPatch = patch.includes('.') && patch.split('.').length === 2 ? `${patch}.1` : patch;
  return `https://ddragon.leagueoflegends.com/cdn/${ddragonPatch}/img/item/${itemId}.png`;
}

export function getSummonerSpellIconUrl(spellId: number, patch: string): string {
  if (spellId <= 0) return '';
  const ddragonPatch = patch.includes('.') && patch.split('.').length === 2 ? `${patch}.1` : patch;
  const spellNames: Record<number, string> = {
    1: 'Boost',      // Cleanse
    3: 'Exhaust',
    4: 'Flash',
    6: 'Haste',      // Ghost
    7: 'Heal',
    11: 'Smite',
    12: 'Teleport',
    14: 'Dot',       // Ignite
    21: 'Barrier',
  };
  const name = spellNames[spellId] || 'Flash';
  return `https://ddragon.leagueoflegends.com/cdn/${ddragonPatch}/img/spell/Summoner${name}.png`;
}
