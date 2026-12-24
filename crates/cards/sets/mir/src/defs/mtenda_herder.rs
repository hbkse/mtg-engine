use crate::ids::MTENDA_HERDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Mtenda Herder: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MTENDA_HERDER,
        "Mtenda Herder",
        "{W}",
        &["Human", "Scout"],
        1,
        1,
    )
    .with_ability(Ability::flanking())
}
