use crate::helpers::*;
use crate::ids::ARMORY_OF_IROAS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Armory of Iroas: Whenever equipped creature attacks, put a +1/+1 counter on it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ARMORY_OF_IROAS, "Armory of Iroas", "{2}", "{2}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever equipped creature attacks, put a +1/+1 counter on it."),
    )
}
