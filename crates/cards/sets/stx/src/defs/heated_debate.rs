use crate::ids::HEATED_DEBATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heated Debate: This spell can't be countered. (This includes by the ward ability.)
// Heated Debate deals 4 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEATED_DEBATE, "Heated Debate", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Planeswalker),
            )],
            Effect::damage(4, 0),
        )
}
