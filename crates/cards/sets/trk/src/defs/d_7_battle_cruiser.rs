use crate::helpers::*;
use crate::ids::D_7_BATTLE_CRUISER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// D-7 Battle Cruiser: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 3+ | At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token with haste. Sacrifice it at the beginning of the next end step.
// 8+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(D_7_BATTLE_CRUISER, "D-7 Battle Cruiser", "{1}{R}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(3, 3)
        .with_ability(Ability::station())
        .station_symbol(
            3,
            vec![Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("trk", token_ids::KLINGON_WARRIOR), 1).named("created"),
                    // Rule 603.7c: the token created, not "this ability".
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token with haste. Sacrifice it at the beginning of the next end step.")],
            false,
        )
        .station_symbol(8, vec![Ability::Keyword(Keyword::Flying)], true)
}
