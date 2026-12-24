use crate::ids::HARD_WON_JITTE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hard-Won Jitte: Equipped creature has double strike.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HARD_WON_JITTE, "Hard-Won Jitte", "{1}{R}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(Ability::equip("{2}"))
}
