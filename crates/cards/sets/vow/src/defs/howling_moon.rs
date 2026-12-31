use crate::helpers::*;
use crate::ids::HOWLING_MOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Howling Moon: At the beginning of combat on your turn, target Wolf or Werewolf you control gets +2/+2 until end of turn.
// Whenever an opponent casts their second spell each turn, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOWLING_MOON, "Howling Moon", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Wolf").subtype("Werewolf").you_control())],
                Effect::pump(0, 2, 2),
            )
            .with_text("At the beginning of combat on your turn, target Wolf or Werewolf you control gets +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().nth_among_spells_this_turn(2, ObjectFilter::spell()),
                ),
                vec![],
                Effect::create_tokens(token("vow", token_ids::WOLF_2_2_GREEN), 1),
            )
            .with_text("Whenever an opponent casts their second spell each turn, create a 2/2 green Wolf creature token."),
        )
}
