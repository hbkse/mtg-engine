use crate::helpers::*;
use crate::ids::PATROL_SIGNALER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Patrol Signaler: {1}{W}, {Q}: Create a 1/1 white Kithkin Soldier creature token. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATROL_SIGNALER, "Patrol Signaler", "{1}{W}", &["Kithkin", "Soldier"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Untap],
                vec![],
                Effect::create_tokens(token("eve", token_ids::KITHKIN_SOLDIER), 1),
            )
            .with_text("{1}{W}, {Q}: Create a 1/1 white Kithkin Soldier creature token. ({Q} is the untap symbol.)"),
        )
}
