use crate::helpers::*;
use crate::ids::LOSSARNACH_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lossarnach Captain: First strike
// Whenever this creature or another Human you control enters, tap target creature an opponent controls.
// At the beginning of your upkeep, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOSSARNACH_CAPTAIN, "Lossarnach Captain", "{3}{W}", &["Human", "Soldier"], 3, 1)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                // This creature itself, whatever its types.
                Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent().subtype("Human"),
                ])),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever this creature or another Human you control enters, tap target creature an opponent controls."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens(token("ltc", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 white Human Soldier creature token."),
        )
}
