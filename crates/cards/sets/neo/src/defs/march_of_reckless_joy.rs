use crate::ids::MARCH_OF_RECKLESS_JOY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// March of Reckless Joy: As an additional cost to cast this spell, you may exile any number of red cards from your hand. This spell costs {2} less to cast for each card exiled this way.
// Exile the top X cards of your library. You may play up to two of those cards until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MARCH_OF_RECKLESS_JOY, "March of Reckless Joy", "{X}{R}")
        // Rules 601.2b / 601.2f: the cards exiled reduce the total cost.
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_hand().you_own().color(Color::Red),
            together: vec![],
        }))
        .with_ability(Ability::CostsLessBy(Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }),
            2,
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::X),
                })
                .named("exiled"),
                // Rule 601.3: any two of them, each chosen as it's played
                // (the card's ruling).
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfYourNextTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        up_to: Some(2),
                        ..Default::default()
                    },
                },
            ]),
        )
}
