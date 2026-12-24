use crate::helpers::*;
use crate::ids::SPITEFUL_PRANKSTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiteful Prankster: During your turn, this creature has first strike.
// Whenever another creature dies, this creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPITEFUL_PRANKSTER, "Spiteful Prankster", "{2}{R}", &["Devil"], 3, 2)
        .with_ability(self_static(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(1, 0),
            )
            .with_text("Whenever another creature dies, this creature deals 1 damage to target player or planeswalker."),
        )
}
