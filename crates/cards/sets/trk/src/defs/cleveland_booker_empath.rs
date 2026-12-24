use crate::helpers::*;
use crate::ids::CLEVELAND_BOOKER_EMPATH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cleveland Booker, Empath: Landfall — Whenever a land you control enters, create a 2/2 red and green Worm creature token with "This token can't block."
// {8}: Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEVELAND_BOOKER_EMPATH,
        "Cleveland Booker, Empath",
        "{2}{R/G}{R/G}",
        &["Kwejian", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("trk", token_ids::WORM_2_2_RED_GREEN), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 2/2 red and green Worm creature token with \"This token can't block.\""),
    )
    .with_ability(
        Ability::activated(vec![mana("{8}")], vec![], pump_team(2, 0))
            .with_text("{8}: Creatures you control get +2/+0 until end of turn."),
    )
}
