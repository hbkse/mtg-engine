use crate::helpers::*;
use crate::ids::COSMIC_REBIRTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Cosmic Rebirth: Choose target permanent card in your graveyard. If it has mana value 3 or less, you may put it onto the battlefield. If you don't put it onto the battlefield, put it into your hand.
// You gain 3 life.
pub fn card() -> CardDefinition {
    let put_onto_battlefield = || Effect::PutOntoBattlefield {
        what: Objects::Target(0),
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    };
    CardDefinition::instant(COSMIC_REBIRTH, "Cosmic Rebirth", "{1}{G}{W}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).you_own(),
        )],
        Effect::seq(vec![
            // "You may put it onto the battlefield; if you don't, put it into
            // your hand": the player picks one of the two (608.2d).
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
                },
                Effect::ChoiceOf(vec![
                    put_onto_battlefield(),
                    Effect::ReturnToHand(Objects::Target(0)),
                ]),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            Effect::gain_life(3),
        ]),
    )
}
