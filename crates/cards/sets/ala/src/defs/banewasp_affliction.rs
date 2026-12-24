use crate::ids::BANEWASP_AFFLICTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::target::ObjectFilter;

// Banewasp Affliction: Enchant creature
// When enchanted creature dies, that creature's controller loses life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BANEWASP_AFFLICTION,
        "Banewasp Affliction",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            // The dead creature is judged as it last existed.
            Effect::LoseLife {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("When enchanted creature dies, that creature's controller loses life equal to its toughness."),
    )
}
