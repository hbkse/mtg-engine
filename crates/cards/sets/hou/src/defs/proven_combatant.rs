use crate::ids::PROVEN_COMBATANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Eternalize {4}{U}{U} ({4}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Warrior with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROVEN_COMBATANT,
        "Proven Combatant",
        "{U}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::eternalize("{4}{U}{U}"))
}
