use crate::ids::ZEPHYR_WINDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zephyr Winder: Flying
// Whenever this creature deals combat damage to a player, untap up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYR_WINDER, "Zephyr Winder", "{1}{U}", &["Elemental"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::creature().optional()],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("Whenever this creature deals combat damage to a player, untap up to one target creature."),
        )
}
