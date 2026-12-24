use crate::helpers::*;
use crate::ids::HAKBAL_OF_THE_SURGING_SOUL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hakbal of the Surging Soul: At the beginning of combat on your turn, each Merfolk creature you control explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the exploring creature, then put the card back or put it into your graveyard.)
// Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If you don't, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAKBAL_OF_THE_SURGING_SOUL,
        "Hakbal of the Surging Soul",
        "{2}{G}{U}",
        &["Merfolk", "Scout"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::explores(Objects::Matching(creatures_you_control().subtype("Merfolk"))),
        )
        .with_text("At the beginning of combat on your turn, each Merfolk creature you control explores."),
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("land"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("land"),
                    n: 0,
                },
                Effect::draw(1),
            ),
        ]))
        .with_text("Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If you don't, draw a card."),
    )
}
