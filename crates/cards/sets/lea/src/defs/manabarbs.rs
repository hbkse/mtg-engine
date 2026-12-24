use crate::ids::MANABARBS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Manabarbs: Whenever a player taps a land for mana, this enchantment deals 1
// damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANABARBS, "Manabarbs", "{3}{R}").with_ability(
        // Rules 106.12a / 605.1b: it adds no mana, so it uses the stack.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever a player taps a land for mana, this enchantment deals 1 damage to that player.",
        ),
    )
}
