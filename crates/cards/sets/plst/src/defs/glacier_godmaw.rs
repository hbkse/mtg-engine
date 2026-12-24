use crate::helpers::*;
use crate::ids::GLACIER_GODMAW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Glacier Godmaw: Trample
// When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// Landfall — Whenever a land you control enters, creatures you control get +1/+1 and gain vigilance and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLACIER_GODMAW,
        "Glacier Godmaw",
        "{5}{G}{G}",
        &["Leviathan"],
        6,
        6,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("When this creature enters, create a Lander token."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
            ]),
        )
        .with_text(
            "Landfall — Whenever a land you control enters, creatures you control get +1/+1 and gain vigilance and haste until end of turn.",
        ),
    )
}
