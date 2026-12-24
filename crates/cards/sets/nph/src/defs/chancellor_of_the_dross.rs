use crate::ids::CHANCELLOR_OF_THE_DROSS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Chancellor of the Dross: You may reveal this card from your opening hand. If you do, at the beginning of the first upkeep, each opponent loses 3 life, then you gain life equal to the life lost this way.
// Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCELLOR_OF_THE_DROSS,
        "Chancellor of the Dross",
        "{4}{B}{B}{B}",
        &["Phyrexian", "Vampire"],
        6,
        6,
    )
    .with_ability(mtg_engine_core::ability::Ability::Static(
        mtg_engine_core::ability::StaticAbility::may_reveal_from_opening_hand(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: mtg_engine_core::effect::Amount::Fixed(3),
            }
            .named("life"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: mtg_engine_core::effect::Amount::named("life"),
            },
        ])),
    ))
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
