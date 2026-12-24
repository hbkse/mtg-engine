use crate::helpers::*;
use crate::ids::STONE_IDOL_TRAP;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Stone Idol Trap: This spell costs {1} less to cast for each attacking creature.
// Create a 6/12 colorless Construct artifact creature token with trample. Exile it at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONE_IDOL_TRAP, "Stone Idol Trap", "{5}{R}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(ObjectFilter::creature().attacking()),
            condition: None,
        })
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("wwk", token_ids::CONSTRUCT_6_12_COLORLESS), 1)
                    .named("created"),
                Effect::Delayed {
                    at: DelayedAt::NextEndStepOf(PlayerRef::Controller),
                    effect: Box::new(Effect::exile(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
}
