use crate::helpers::*;
use crate::ids::VENSER_VISIONARY_TRAVELER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venser, Visionary Traveler: Each nontoken creature you control that wasn't cast from your hand enters with two additional +1/+1 counters on it.
// +1: Exile up to one other target permanent you control. At the beginning of the next end step, return that card to the battlefield under its owner's control.
// −2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand.
// Venser, Visionary Traveler can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VENSER_VISIONARY_TRAVELER,
        "Venser, Visionary Traveler",
        "{3}{W}{U}",
        "Venser",
        4,
    )
    .legendary()
    // Rule 614.1c: one put onto the battlefield without being cast, or cast from elsewhere.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().token(false).not_cast_from_hand(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().other()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the card exiled is fixed as the delayed trigger is created.
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
        .with_text("+1: Exile up to one other target permanent you control. At the beginning of the next end step, return that card to the battlefield under its owner's control."),
    )
    .with_ability(
        // Two players: the one opponent's permanent.
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−2: For each opponent, return up to one target nonland permanent that player controls to its owner's hand."),
    )
}
