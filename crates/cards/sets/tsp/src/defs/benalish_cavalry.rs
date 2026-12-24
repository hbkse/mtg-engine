use crate::ids::BENALISH_CAVALRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Benalish Cavalry: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_CAVALRY,
        "Benalish Cavalry",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
}
