use crate::helpers::*;
use crate::ids::TILONALLIS_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::DelayedAt;

// Tilonalli's Summoner: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Whenever this creature attacks, you may pay {X}{R}. If you do, create X 1/1 red Elemental creature tokens that are tapped and attacking. At the beginning of the next end step, exile those tokens unless you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TILONALLIS_SUMMONER,
        "Tilonalli's Summoner",
        "{1}{R}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("rix", token_ids::ELEMENTAL_1_1_RED)),
                        count: Amount::X,
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }.named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    // Rule 603.7c: "those tokens" are the ones just created.
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::when(
                            Condition::Not(Box::new(Condition::citys_blessing())),
                            Effect::exile(Objects::named("created")),
                        ),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {X}{R}. If you do, create X 1/1 red Elemental creature tokens that are tapped and attacking. At the beginning of the next end step, exile those tokens unless you have the city's blessing."),
    )
}
