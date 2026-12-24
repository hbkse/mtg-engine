use crate::helpers::*;
use crate::ids::SIGARDAS_AID;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sigarda's Aid: You may cast Aura and Equipment spells as though they had flash.
// Whenever an Equipment you control enters, you may attach it to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SIGARDAS_AID, "Sigarda's Aid", "{W}")
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().subtype("Aura").subtype("Equipment"),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Equipment").you_control()),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::Triggering,
                        to: Objects::Target(0),
                    }),
                },
            )
            .with_text("Whenever an Equipment you control enters, you may attach it to target creature you control."),
        )
}
