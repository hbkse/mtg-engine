use crate::helpers::*;
use crate::ids::BRONZEBEAK_FORAGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bronzebeak Foragers: When this creature enters, for each opponent, exile up to one target nonland permanent that player controls until this creature leaves the battlefield.
// {X}{W}: Put target card with mana value X exiled with this creature into its owner's graveyard. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRONZEBEAK_FORAGERS,
        "Bronzebeak Foragers",
        "{3}{W}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).one_per_controller()],
            Effect::Exile {
                what: Objects::EachTarget,
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, for each opponent, exile up to one target nonland permanent that player controls until this creature leaves the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile()
                    .exiled_with_source()
                    .mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::PutIntoGraveyard(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("{X}{W}: Put target card with mana value X exiled with this creature into its owner's graveyard. You gain X life."),
    )
}
