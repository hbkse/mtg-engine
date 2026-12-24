use crate::helpers::*;
use crate::ids::VITU_GHAZI_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vitu-Ghazi Guildmage: {4}{G}{W}: Create a 3/3 green Centaur creature token.
// {2}{G}{W}: Populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITU_GHAZI_GUILDMAGE,
        "Vitu-Ghazi Guildmage",
        "{G}{W}",
        &["Dryad", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{W}")],
            vec![],
            Effect::create_tokens(token("rtr", token_ids::CENTAUR_3_3_GREEN), 1),
        )
        .with_text("{4}{G}{W}: Create a 3/3 green Centaur creature token."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}{W}")], vec![], Effect::populate())
            .with_text("{2}{G}{W}: Populate."),
    )
}
