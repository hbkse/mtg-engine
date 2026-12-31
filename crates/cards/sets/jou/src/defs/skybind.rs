use crate::helpers::*;
use crate::ids::SKYBIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skybind: Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SKYBIND, "Skybind", "{3}{W}{W}").with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Enchantment),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // "That card": the object it became in exile (400.7j); a
                // token stays in exile (111.8).
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            ]),
        )
        .with_text("Constellation — Whenever this enchantment or another enchantment you control enters, exile target nonenchantment permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
