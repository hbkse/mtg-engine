use crate::helpers::*;
use crate::ids::SPAWNSIRE_OF_ULAMOG;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spawnsire of Ulamog: Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)
// {4}: Create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
// {20}: Cast any number of Eldrazi spells from among cards you own outside the game without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWNSIRE_OF_ULAMOG,
        "Spawnsire of Ulamog",
        "{10}",
        &["Eldrazi"],
        7,
        11,
    )
    .with_ability(Ability::annihilator(1))
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 2),
        )
        .with_text("{4}: Create two 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{20}")],
            vec![],
            // Rules 400.11b / 608.2g: the Eldrazi cards are brought in and
            // cast as it resolves; 601.2b-c: judged as the spells cast.
            Effect::CastAnyNumber {
                what: Objects::Matching(ObjectFilter::card_outside_the_game().subtype("Eldrazi")),
                free: true,
                max: None,
                play_lands: false,
                spells: Some(ObjectFilter::spell().subtype("Eldrazi")),
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
            },
        )
        .with_text("{20}: Cast any number of Eldrazi spells from among cards you own outside the game without paying their mana costs."),
    )
}
