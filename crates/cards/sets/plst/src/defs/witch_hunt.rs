use crate::ids::WITCH_HUNT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Witch Hunt: Players can't gain life.
// At the beginning of your upkeep, this enchantment deals 4 damage to you.
// At the beginning of your end step, target opponent chosen at random gains control of this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WITCH_HUNT, "Witch Hunt", "{4}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::damage(4, DamageTo::Players(PlayerRef::Controller)),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 4 damage to you."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::opponent().at_random()],
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            )
            .with_text("At the beginning of your end step, target opponent chosen at random gains control of this enchantment."),
        )
}
