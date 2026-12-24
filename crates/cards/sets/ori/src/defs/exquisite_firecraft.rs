use crate::helpers::*;
use crate::ids::EXQUISITE_FIRECRAFT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Exquisite Firecraft: Exquisite Firecraft deals 4 damage to any target.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, this spell can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXQUISITE_FIRECRAFT, "Exquisite Firecraft", "{1}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::AmountAtLeast {
                amount: count(instant_or_sorcery_in_your_graveyard()),
                n: 2,
            },
            ability: Box::new(StaticAbility::cant_be_countered(
                ObjectFilter::spell().this(),
            )),
        }))
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
