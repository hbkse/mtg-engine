use crate::ids::FALLEN_ASKARI;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fallen Askari: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLEN_ASKARI,
        "Fallen Askari",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
