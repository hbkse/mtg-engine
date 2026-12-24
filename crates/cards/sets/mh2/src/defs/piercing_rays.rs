use crate::helpers::*;
use crate::ids::PIERCING_RAYS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Piercing Rays: Exile target tapped creature.
// Forecast — {2}{W}, Reveal this card from your hand: Tap target untapped creature. (Activate this ability only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PIERCING_RAYS, "Piercing Rays", "{1}{W}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::forecast(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().tapped(false))],
            Effect::Tap(Objects::Target(0)),
            "Forecast — {2}{W}, Reveal this card from your hand: Tap target untapped creature. (Activate this ability only during your upkeep and only once each turn.)",
        ))
}
