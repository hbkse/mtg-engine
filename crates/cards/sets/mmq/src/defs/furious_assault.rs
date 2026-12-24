use crate::ids::FURIOUS_ASSAULT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furious Assault: Whenever you cast a creature spell, this enchantment deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FURIOUS_ASSAULT, "Furious Assault", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast a creature spell, this enchantment deals 1 damage to target player or planeswalker."),
    )
}
