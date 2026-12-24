use crate::helpers::*;
use crate::ids::PLUMES_OF_PEACE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plumes of Peace: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// Forecast — {W}{U}, Reveal this card from your hand: Tap target creature. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PLUMES_OF_PEACE,
        "Plumes of Peace",
        "{1}{W}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(Ability::forecast(
        vec![mana("{W}{U}")],
        vec![TargetSpec::creature()],
        Effect::Tap(Objects::Target(0)),
        "Forecast — {W}{U}, Reveal this card from your hand: Tap target creature. (Activate only during your upkeep and only once each turn.)",
    ))
}
