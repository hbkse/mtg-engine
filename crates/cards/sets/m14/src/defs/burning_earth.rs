use crate::ids::BURNING_EARTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Burning Earth: Whenever a player taps a nonbasic land for mana, this
// enchantment deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BURNING_EARTH, "Burning Earth", "{3}{R}").with_ability(
        // Rules 106.12a / 605.1b: it adds no mana, so it uses the stack.
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            ),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a player taps a nonbasic land for mana, this enchantment deals 1 damage to that player."),
    )
}
