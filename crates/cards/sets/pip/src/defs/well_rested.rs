use crate::helpers::*;
use crate::ids::WELL_RESTED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Well Rested: Enchant creature
// Enchanted creature has "Whenever this creature becomes untapped, put two +1/+1 counters on it, then you gain 2 life and draw a card. This ability triggers only once each turn."
pub fn card() -> CardDefinition {
    CardDefinition::aura(WELL_RESTED, "Well Rested", "{1}{G}", ObjectFilter::creature()).with_ability(have(
        ObjectFilter::attached(),
        Ability::triggered_once_per_turn(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                plus_one(Objects::This, 2),
                Effect::gain_life(2),
                Effect::draw(1),
            ]),
        )
        .with_text("Whenever this creature becomes untapped, put two +1/+1 counters on it, then you gain 2 life and draw a card. This ability triggers only once each turn."),
    ))
}
