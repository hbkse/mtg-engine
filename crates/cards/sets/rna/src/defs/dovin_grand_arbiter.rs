use crate::helpers::*;
use crate::ids::DOVIN_GRAND_ARBITER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Dovin, Grand Arbiter: +1: Until end of turn, whenever a creature you control deals combat damage to a player, put a loyalty counter on Dovin.
// −1: Create a 1/1 colorless Thopter artifact creature token with flying. You gain 1 life.
// −7: Look at the top ten cards of your library. Put three of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DOVIN_GRAND_ARBITER,
        "Dovin, Grand Arbiter",
        "{1}{W}{U}",
        "Dovin",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 603.7b: a delayed trigger for the rest of the turn.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::Loyalty,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .with_text("+1: Until end of turn, whenever a creature you control deals combat damage to a player, put a loyalty counter on Dovin."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("rna", token_ids::THOPTER_1_1_COLORLESS), 1),
                Effect::gain_life(1),
            ]),
        )
        .with_text("−1: Create a 1/1 colorless Thopter artifact creature token with flying. You gain 1 life."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::card_in_library(),
                min: 3,
                max: 3,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("−7: Look at the top ten cards of your library. Put three of them into your hand and the rest on the bottom of your library in a random order."),
    )
}
