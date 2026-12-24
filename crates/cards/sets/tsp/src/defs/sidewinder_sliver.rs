use crate::ids::SIDEWINDER_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sidewinder Sliver: All Sliver creatures have flanking. (Whenever a creature without flanking blocks a Sliver, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDEWINDER_SLIVER,
        "Sidewinder Sliver",
        "{W}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Sliver"),
        ability: Box::new(Ability::flanking()),
    }))
}
