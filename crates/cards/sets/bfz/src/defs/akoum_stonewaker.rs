use crate::helpers::*;
use crate::ids::AKOUM_STONEWAKER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Akoum Stonewaker: Landfall — Whenever a land you control enters, you may pay {2}{R}. If you do, create a 3/1 red Elemental creature token with trample and haste. Exile that token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_STONEWAKER,
        "Akoum Stonewaker",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::create_tokens(
                        token("bfz", token_ids::ELEMENTAL_3_1_RED_TRAMPLE_HASTE),
                        1,
                    ).named("created"),
                    // Rule 603.7c: the token the previous instruction made.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may pay {2}{R}. If you do, create a 3/1 red Elemental creature token with trample and haste. Exile that token at the beginning of the next end step."),
    )
}
