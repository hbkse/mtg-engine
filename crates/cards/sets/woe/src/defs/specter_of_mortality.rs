use crate::helpers::*;
use crate::ids::SPECTER_OF_MORTALITY;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Specter of Mortality: Flying
// When this creature enters, you may exile one or more creature cards from your graveyard. When you do, each other creature gets -X/-X until end of turn, where X is the number of cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTER_OF_MORTALITY,
        "Specter of Mortality",
        "{3}{B}{B}",
        &["Specter"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            // Rule 603.12: "when you do" — only if one or more were exiled.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::SetX(Amount::named("taken")),
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::Pump {
                            what: Objects::Matching(ObjectFilter::creature().other()),
                            power: Amount::Scaled(Box::new(Amount::X), -1),
                            toughness: Amount::Scaled(Box::new(Amount::X), -1),
                        }),
                    },
                ]),
            ),
        ]))
        .with_text("When this creature enters, you may exile one or more creature cards from your graveyard. When you do, each other creature gets -X/-X until end of turn, where X is the number of cards exiled this way."),
    )
}
