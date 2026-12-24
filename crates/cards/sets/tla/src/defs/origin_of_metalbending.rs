use crate::helpers::*;
use crate::ids::ORIGIN_OF_METALBENDING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Origin of Metalbending: Choose one —
// • Destroy target artifact or enchantment.
// • Put a +1/+1 counter on target creature you control. It gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORIGIN_OF_METALBENDING, "Origin of Metalbending", "{1}{G}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            ),
        ])
}
