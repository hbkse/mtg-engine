use crate::helpers::*;
use crate::ids::WORF_STILL_NOT_MERRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Worf, Still Not Merry: Whenever Worf attacks, for each attacking non-Faerie creature, create a tapped and attacking 1/1 blue Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORF_STILL_NOT_MERRY,
        "Worf, Still Not Merry",
        "{3}{R}{W}",
        &["Klingon", "Warrior", "Officer"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("trc", token_ids::FAERIE_1_1_BLUE_FLYING),
                    count(ObjectFilter::creature().attacking().not_subtype("Faerie")),
                )
                .tokens_tapped()
                .named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever Worf attacks, for each attacking non-Faerie creature, create a tapped and attacking 1/1 blue Faerie creature token with flying."),
    )
}
