use crate::helpers::*;
use crate::ids::DEVOUT_CHAPLAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devout Chaplain: {T}, Tap two untapped Humans you control: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOUT_CHAPLAIN,
        "Devout Chaplain",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Human")
                        .other(),
                    2,
                ),
            ],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text(
            "{T}, Tap two untapped Humans you control: Exile target artifact or enchantment.",
        ),
    )
}
