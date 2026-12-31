use crate::helpers::*;
use crate::ids::DENY_ENTRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deny Entry: Counter target creature spell. Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DENY_ENTRY, "Deny Entry", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        Effect::seq(vec![Effect::counter(0), draw_then_discard(1, 1)]),
    )
}
