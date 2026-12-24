use crate::helpers::*;
use crate::ids::TEMPORAL_TRIBULATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Temporal Tribulation: Exile two target permanents you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step.
// Flashback {5}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMPORAL_TRIBULATION, "Temporal Tribulation", "{2}{U}")
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().you_control()),
                TargetSpec::object(ObjectFilter::permanent().you_control())
                    .different_from_target(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                // Rule 603.7c: the exiled cards, fixed now (tokens don't return).
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_ability(Ability::flashback("{5}{U}"))
}
