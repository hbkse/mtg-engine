use crate::helpers::*;
use crate::ids::SAI_OF_THE_SHINOBI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sai of the Shinobi: Equipped creature gets +1/+1.
// Whenever a creature you control enters, you may attach this Equipment to it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SAI_OF_THE_SHINOBI, "Sai of the Shinobi", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text(
                "Whenever a creature you control enters, you may attach this Equipment to it.",
            ),
        )
}
