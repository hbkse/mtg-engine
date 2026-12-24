use crate::ids::PYROSTATIC_PILLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pyrostatic Pillar: Whenever a player casts a spell with mana value 3 or less, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROSTATIC_PILLAR, "Pyrostatic Pillar", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().max_mana_value(3)),
            vec![],
            Effect::damage(2, DamageTo::Players(PlayerRef::Triggering)),
        )
        .with_text("Whenever a player casts a spell with mana value 3 or less, this enchantment deals 2 damage to that player."),
    )
}
