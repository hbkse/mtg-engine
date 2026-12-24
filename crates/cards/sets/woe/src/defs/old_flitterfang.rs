use crate::helpers::*;
use crate::ids::OLD_FLITTERFANG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Old Flitterfang: Flying
// At the beginning of each end step, if a creature died this turn, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {2}{B}, Sacrifice another creature or artifact: Old Flitterfang gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLD_FLITTERFANG,
        "Old Flitterfang",
        "{4}{B}",
        &["Rat", "Faerie"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::create_tokens(token("woe", token_ids::FOOD), 1),
        )
        .with_text("At the beginning of each end step, if a creature died this turn, create a Food token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{2}{B}, Sacrifice another creature or artifact: Old Flitterfang gets +2/+2 until end of turn."),
    )
}
