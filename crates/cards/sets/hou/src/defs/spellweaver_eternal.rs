use crate::ids::SPELLWEAVER_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLWEAVER_ETERNAL,
        "Spellweaver Eternal",
        "{1}{U}",
        &["Zombie", "Snake", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::afflict(2))
}
