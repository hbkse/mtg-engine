use crate::helpers::*;
use crate::ids::STITCHERS_APPRENTICE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Stitcher's Apprentice: {1}{U}, {T}: Create a 2/2 blue Homunculus creature token, then sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHERS_APPRENTICE,
        "Stitcher's Apprentice",
        "{1}{U}",
        &["Homunculus"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("isd", token_ids::HOMUNCULUS_2_2_BLUE), 1),
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: creatures_you_control(),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text(
            "{1}{U}, {T}: Create a 2/2 blue Homunculus creature token, then sacrifice a creature.",
        ),
    )
}
