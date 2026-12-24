use crate::helpers::*;
use crate::ids::AERITH_RESCUE_MISSION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aerith Rescue Mission: Choose one —
// • Take the Elevator — Create three 1/1 colorless Hero creature tokens.
// • Take 59 Flights of Stairs — Tap up to three target creatures. Put a stun counter on one of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AERITH_RESCUE_MISSION, "Aerith Rescue Mission", "{3}{W}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("fin", token_ids::HERO_1_1_COLORLESS), 3),
        ),
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature().among_targets(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutCounters {
                    on: Objects::named("chosen"),
                    counter: stun(),
                    count: Amount::Fixed(1),
                },
            ]),
        ),
    ])
}
