use crate::ids::UNDERWORLD_DREAMS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Underworld Dreams: Whenever an opponent draws a card, this enchantment deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNDERWORLD_DREAMS, "Underworld Dreams", "{B}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever an opponent draws a card, this enchantment deals 1 damage to that player.",
        ),
    )
}
