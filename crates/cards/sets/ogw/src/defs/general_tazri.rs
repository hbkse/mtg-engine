use crate::helpers::*;
use crate::ids::GENERAL_TAZRI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// General Tazri: When General Tazri enters, you may search your library for an Ally creature card, reveal it, put it into your hand, then shuffle.
// {W}{U}{B}{R}{G}: Ally creatures you control get +X/+X until end of turn, where X is the number of colors among those creatures.
pub fn card() -> CardDefinition {
    let allies = || ObjectFilter::creature().subtype("Ally").you_control();
    CardDefinition::creature(
        GENERAL_TAZRI,
        "General Tazri",
        "{4}{W}",
        &["Human", "Ally"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .with(mtg_engine_core::target::Predicate::Type(vec![
                        CardType::Creature,
                    ]))
                    .subtype("Ally"),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When General Tazri enters, you may search your library for an Ally creature card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(allies()),
                power: Amount::Aggregate {
                    over: Objects::Matching(allies()),
                    what: Aggregate::DistinctColors,
                },
                toughness: Amount::Aggregate {
                    over: Objects::Matching(allies()),
                    what: Aggregate::DistinctColors,
                },
            },
        )
        .with_text("{W}{U}{B}{R}{G}: Ally creatures you control get +X/+X until end of turn, where X is the number of colors among those creatures."),
    )
}
