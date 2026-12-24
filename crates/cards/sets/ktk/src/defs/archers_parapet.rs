use crate::helpers::*;
use crate::ids::ARCHERS_PARAPET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Archers' Parapet: Defender
// {1}{B}, {T}: Each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHERS_PARAPET,
        "Archers' Parapet",
        "{1}{G}",
        &["Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{1}{B}, {T}: Each opponent loses 1 life."),
    )
}
