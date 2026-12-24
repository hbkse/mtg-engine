use crate::ids::PROPAGANDA;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Propaganda: Creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROPAGANDA, "Propaganda", "{2}{U}").with_ability(Ability::Static(
        StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{2}").unwrap(),
        ),
    ))
}
