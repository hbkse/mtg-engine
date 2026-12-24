use crate::ids::RAKING_CANOPY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, That};
use mtg_engine_core::target::ObjectFilter;

// Raking Canopy: Whenever a creature with flying attacks you, this enchantment deals 4 damage to it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAKING_CANOPY, "Raking Canopy", "{1}{G}{G}").with_ability(
        Ability::triggered(
            // Rule 508.1b: attacking you, not a planeswalker you control.
            Trigger::attacks(
                ObjectFilter::creature()
                    .with_keyword(Keyword::Flying)
                    .attacking_player(mtg_engine_core::target::ControllerFilter::You),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::That(That::Triggering),
                amount: Amount::Fixed(4),
            },
        )
        .with_text(
            "Whenever a creature with flying attacks you, this enchantment deals 4 damage to it.",
        ),
    )
}
