use crate::helpers::*;
use crate::ids::JUNKYARD_GENIUS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Junkyard Genius: When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {1}{B}{R}, Sacrifice another creature or artifact: Until end of turn, other creatures you control get +1/+0 and gain menace and haste.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(
        JUNKYARD_GENIUS,
        "Junkyard Genius",
        "{1}{B}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(create_powerstones(1))
            .with_text("When this creature enters, create a tapped Powerstone token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Artifact])
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                pump_all(others(), Amount::Fixed(1)),
                Effect::gain_keyword(Objects::Matching(others()), Keyword::Menace),
                Effect::gain_keyword(Objects::Matching(others()), Keyword::Haste),
            ]),
        )
        .with_text("{1}{B}{R}, Sacrifice another creature or artifact: Until end of turn, other creatures you control get +1/+0 and gain menace and haste."),
    )
}
