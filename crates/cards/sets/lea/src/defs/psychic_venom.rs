use crate::ids::PSYCHIC_VENOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Psychic Venom: Enchant land
// Whenever enchanted land becomes tapped, this Aura deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PSYCHIC_VENOM,
        "Psychic Venom",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted land becomes tapped, this Aura deals 2 damage to that land's controller."),
    )
}
