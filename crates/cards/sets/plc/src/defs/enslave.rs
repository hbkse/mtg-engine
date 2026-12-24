use crate::ids::ENSLAVE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Enslave: Enchant creature
// You control enchanted creature.
// At the beginning of your upkeep, enchanted creature deals 1 damage to its owner.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ENSLAVE, "Enslave", "{4}{B}{B}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 108.3: its owner, not its controller.
                Effect::DealDamage {
                    from: Objects::Attached,
                    to: DamageTo::Players(PlayerRef::OwnerOfAttached),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "At the beginning of your upkeep, enchanted creature deals 1 damage to its owner.",
            ),
        )
}
