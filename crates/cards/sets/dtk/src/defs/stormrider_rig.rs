use crate::helpers::*;
use crate::ids::STORMRIDER_RIG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stormrider Rig: Equipped creature gets +1/+1.
// Whenever a creature you control enters, you may attach this Equipment to it.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(STORMRIDER_RIG, "Stormrider Rig", "{2}", "{2}")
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
