use crate::helpers::*;
use crate::ids::SPECTACULAR_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Spectacular Spider-Man: Flash
// {1}: Spectacular Spider-Man gains flying until end of turn.
// {1}, Sacrifice Spectacular Spider-Man: Creatures you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(
        SPECTACULAR_SPIDER_MAN,
        "Spectacular Spider-Man",
        "{1}{W}",
        &["Spider", "Human", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{1}: Spectacular Spider-Man gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(yours(), Keyword::Hexproof),
                Effect::gain_keyword(yours(), Keyword::Indestructible),
            ]),
        )
        .with_text("{1}, Sacrifice Spectacular Spider-Man: Creatures you control gain hexproof and indestructible until end of turn."),
    )
}
