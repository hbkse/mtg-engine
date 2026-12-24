use crate::ids::SULFURIC_VORTEX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::*;

// Sulfuric Vortex: At the beginning of each player's upkeep, this enchantment deals 2 damage to that player.
// If a player would gain life, that player gains no life instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SULFURIC_VORTEX, "Sulfuric Vortex", "{1}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::damage(2, DamageTo::Players(PlayerRef::Triggering)),
            )
            .with_text("At the beginning of each player's upkeep, this enchantment deals 2 damage to that player."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::Any),
            instead: Instead::Effect(Box::new(Effect::seq(vec![]))),
        }))
}
