use crate::helpers::*;
use crate::ids::WINGNUT_BAT_ON_THE_BELFRY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wingnut, Bat on the Belfry: Alliance — Whenever another creature you control enters, Wingnut gains your choice of flying, menace, or haste until end of turn.
// Whenever Wingnut attacks, each other attacking creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGNUT_BAT_ON_THE_BELFRY,
        "Wingnut, Bat on the Belfry",
        "{1}{R}",
        &["Bat", "Mutant"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Flying),
                Effect::gain_keyword(Objects::This, Menace),
                Effect::gain_keyword(Objects::This, Haste),
            ]),
        )
        .with_text("Alliance — Whenever another creature you control enters, Wingnut gains your choice of flying, menace, or haste until end of turn."),
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().attacking().other()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever Wingnut attacks, each other attacking creature gets +1/+0 until end of turn."),
    )
}
