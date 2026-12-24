use crate::helpers::*;
use crate::ids::NULL_BROOCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Null Brooch: {2}, {T}, Discard your hand: Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NULL_BROOCH, "Null Brooch", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::DiscardHand],
            vec![TargetSpec::object(
                ObjectFilter::spell().not_type(CardType::Creature),
            )],
            Effect::counter(0),
        )
        .with_text("{2}, {T}, Discard your hand: Counter target noncreature spell."),
    )
}
