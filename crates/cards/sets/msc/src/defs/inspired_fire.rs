use crate::ids::INSPIRED_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Inspired Fire: This spell costs {1} less to cast for each card you've drawn this turn.
// Inspired Fire deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSPIRED_FIRE, "Inspired Fire", "{3}{R}")
        // Rule 118.7a.
        .with_ability(Ability::CostsLessBy(Amount::cards_drawn_this_turn()))
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
