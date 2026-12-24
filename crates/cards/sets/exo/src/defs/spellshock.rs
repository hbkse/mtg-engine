use crate::ids::SPELLSHOCK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spellshock: Whenever a player casts a spell, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPELLSHOCK, "Spellshock", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever a player casts a spell, this enchantment deals 2 damage to that player.",
        ),
    )
}
