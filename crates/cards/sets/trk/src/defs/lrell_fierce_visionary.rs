use crate::helpers::*;
use crate::ids::LRELL_FIERCE_VISIONARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// L'Rell, Fierce Visionary: At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token with haste. Sacrifice it at the beginning of the next end step.
// {2}, Sacrifice another creature or artifact: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LRELL_FIERCE_VISIONARY,
        "L'Rell, Fierce Visionary",
        "{1}{B}{R}",
        &["Klingon", "Warrior"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("trk", token_ids::KLINGON_WARRIOR), 1).named("created"),
                // Rule 603.7c: "it" is the token this ability created.
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token with haste. Sacrifice it at the beginning of the next end step."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::surveil(1),
        )
        .with_text("{2}, Sacrifice another creature or artifact: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
    )
}
