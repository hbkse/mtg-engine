use crate::helpers::*;
use crate::ids::NYLA_SHIRSHU_SLEUTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nyla, Shirshu Sleuth: When Nyla enters, exile up to one target creature card from your graveyard. If you do, you lose X life and create X Clue tokens, where X is that card's mana value. (A Clue token is an artifact with "{2}, Sacrifice this token: Draw a card.")
// At the beginning of your end step, if you control no Clues, return target card exiled with Nyla to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLA_SHIRSHU_SLEUTH,
        "Nyla, Shirshu Sleuth",
        "{4}{B}",
        &["Mole", "Beast"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
            Effect::seq(vec![
                // Rule 607.2a: exiled "with" it, for the end step ability. With no card
                // exiled, X is 0 and nothing happens.
                Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("exiled"),
                    what: Aggregate::GreatestManaValue,
                }),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("tla", token_ids::CLUE),
                    Amount::X,
                ),
            ]),
        )
        .with_text("When Nyla enters, exile up to one target creature card from your graveyard. If you do, you lose X life and create X Clue tokens, where X is that card's mana value."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_control_no("Clue"),
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile().exiled_with_source(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("At the beginning of your end step, if you control no Clues, return target card exiled with Nyla to its owner's hand."),
    )
}
