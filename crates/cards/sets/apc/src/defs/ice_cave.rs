use crate::ids::ICE_CAVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ice Cave: Whenever a player casts a spell, any other player may pay that spell's mana cost. If a player does, counter the spell. (Mana cost includes color.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ICE_CAVE, "Ice Cave", "{3}{U}{U}")
.with_ability(Ability::triggered(
    Trigger::casts(Who::Any, ObjectFilter::spell()),
    vec![],
    Effect::ForEachPlayer {
        players: PlayerRef::EachOtherThanTriggering,
        effect: Box::new(Effect::PayOrElse {
            payer: PlayerRef::ThatPlayer,
            cost: ResolutionCost::ManaCostOf { of: Objects::Triggering, reduced_by: 0 },
            then: Some(Box::new(Effect::counter(Objects::Triggering))),
            otherwise: None,
        }),
    },
).with_text("Whenever a player casts a spell, any other player may pay that spell's mana cost. If a player does, counter the spell. (Mana cost includes color.)"))
}
