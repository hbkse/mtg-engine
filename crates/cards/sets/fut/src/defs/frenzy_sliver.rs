use crate::ids::FRENZY_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Frenzy Sliver: All Sliver creatures have frenzy 1. (Whenever a Sliver attacks and isn't blocked, it gets +1/+0 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRENZY_SLIVER, "Frenzy Sliver", "{1}{B}", &["Sliver"], 1, 1)
        // Rule 702.68a: every Sliver on the battlefield, whoever controls it.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(Ability::frenzy(1)),
        }))
}
