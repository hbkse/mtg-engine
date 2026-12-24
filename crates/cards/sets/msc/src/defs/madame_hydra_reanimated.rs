use crate::helpers::*;
use crate::ids::MADAME_HYDRA_REANIMATED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Madame Hydra, Reanimated: Menace (This creature can't be blocked except by two or more creatures.)
// Madame Hydra gets +1/+1 for each creature card in your graveyard.
// Whenever Madame Hydra enters or attacks, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MADAME_HYDRA_REANIMATED,
        "Madame Hydra, Reanimated",
        "{3}{B}",
        &["Human", "Horror", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creature_card_in_your_graveyard()),
        toughness: count(creature_card_in_your_graveyard()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever Madame Hydra enters or attacks, mill two cards."),
    )
}
