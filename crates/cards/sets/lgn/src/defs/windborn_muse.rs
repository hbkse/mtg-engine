use crate::ids::WINDBORN_MUSE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Windborn Muse: Flying
// Creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINDBORN_MUSE, "Windborn Muse", "{3}{W}", &["Spirit"], 2, 3)
        .with_keywords(&[Flying])
        // Rule 508.1h: a cost to attack you, not your planeswalkers.
        .with_ability(Ability::Static(StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{2}").unwrap(),
        )))
}
