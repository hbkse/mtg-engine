use crate::helpers::*;
use crate::ids::COLOSSAL_RATTLEWURM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Colossal Rattlewurm: Colossal Rattlewurm has flash as long as you control a Desert.
// Trample
// {1}{G}, Exile this card from your graveyard: Search your library for a Desert card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOSSAL_RATTLEWURM,
        "Colossal Rattlewurm",
        "{2}{G}{G}",
        &["Wurm"],
        6,
        5,
    )
    .with_ability(Ability::has_flash_as_long_as(you_control_one(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .subtype("Desert")
            .you_control(),
    )))
    .with_keywords(&[Trample])
    .with_ability(
        from_graveyard(
            vec![mana("{1}{G}"), Cost::ExileThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .subtype("Desert"),
                1,
                CardDestination::BattlefieldTapped,
            ),
            false,
        )
        .with_text("{1}{G}, Exile this card from your graveyard: Search your library for a Desert card, put it onto the battlefield tapped, then shuffle."),
    )
}
