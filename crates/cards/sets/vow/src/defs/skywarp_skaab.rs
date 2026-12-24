use crate::helpers::*;
use crate::ids::SKYWARP_SKAAB;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};

// Skywarp Skaab: Flying
// When this creature enters, you may exile two creature cards from your graveyard. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWARP_SKAAB,
        "Skywarp Skaab",
        "{3}{U}{U}",
        &["Zombie", "Drake"],
        2,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::when(
            // Two cards must be there to exile.
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 2,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: creature_card_in_your_graveyard(),
                        min: 2,
                        max: 2,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("taken"),
                            n: 2,
                        },
                        Effect::draw(1),
                    ),
                ])),
            },
        ))
        .with_text("When this creature enters, you may exile two creature cards from your graveyard. If you do, draw a card."),
    )
}
