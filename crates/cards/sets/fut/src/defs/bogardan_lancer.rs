use crate::ids::BOGARDAN_LANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Bogardan Lancer: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGARDAN_LANCER,
        "Bogardan Lancer",
        "{1}{R}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(Ability::bloodthirst(1))
    .with_ability(Ability::flanking())
}
