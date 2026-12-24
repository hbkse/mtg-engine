use crate::ids::CREATURE_BOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Creature Bond: Enchant creature
// When enchanted creature dies, this Aura deals damage equal to that creature's toughness to the creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CREATURE_BOND,
        "Creature Bond",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // The creature's toughness is last-known information (608.2h). The
        // Aura is in the graveyard too by then and deals the damage as it last
        // existed.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("When enchanted creature dies, this Aura deals damage equal to that creature's toughness to the creature's controller."),
    )
}
