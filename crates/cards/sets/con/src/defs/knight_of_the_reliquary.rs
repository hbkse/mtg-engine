use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_RELIQUARY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Knight of the Reliquary: This creature gets +1/+1 for each land card in your graveyard.
// {T}, Sacrifice a Forest or Plains: Search your library for a land card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Land)
                .you_own(),
        )
    };
    CardDefinition::creature(
        KNIGHT_OF_THE_RELIQUARY,
        "Knight of the Reliquary",
        "{1}{G}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: lands(),
        toughness: lands(),
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Forest")
                        .subtype("Plains")
                        .you_control(),
                ),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{T}, Sacrifice a Forest or Plains: Search your library for a land card, put it onto the battlefield, then shuffle."),
    )
}
