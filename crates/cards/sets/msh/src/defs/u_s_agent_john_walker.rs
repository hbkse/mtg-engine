use crate::helpers::*;
use crate::ids::U_S_AGENT_JOHN_WALKER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// U.S.Agent, John Walker: When U.S.Agent enters, create a colorless Equipment artifact token named Sturdy Shield with "Equipped creature gets +1/+2" and equip {2}. Attach it to U.S.Agent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        U_S_AGENT_JOHN_WALKER,
        "U.S.Agent, John Walker",
        "{3}{W/B}",
        &["Human", "Soldier", "Hero"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("msh", token_ids::STURDY_SHIELD), 1).named("created"),
            Effect::Attach {
                what: Objects::named("created"),
                to: Objects::This,
            },
        ]))
        .with_text("When U.S.Agent enters, create a colorless Equipment artifact token named Sturdy Shield with \"Equipped creature gets +1/+2\" and equip {2}. Attach it to U.S.Agent."),
    )
}
