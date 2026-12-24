use crate::ids::MEGRIM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Megrim: Whenever an opponent discards a card, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MEGRIM, "Megrim", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::discards(Who::Opponent),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever an opponent discards a card, this enchantment deals 2 damage to that player.",
        ),
    )
}
