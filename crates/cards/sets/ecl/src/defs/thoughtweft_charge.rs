use crate::ids::THOUGHTWEFT_CHARGE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thoughtweft Charge: Target creature gets +3/+3 until end of turn. If a creature entered the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHTWEFT_CHARGE, "Thoughtweft Charge", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::when(
                // Rule 110.2: under your control as it entered.
                Condition::happened_this_turn(
                    EventFilter::enters(ObjectFilter::creature()).by(Who::You),
                ),
                Effect::draw(1),
            ),
        ]),
    )
}
