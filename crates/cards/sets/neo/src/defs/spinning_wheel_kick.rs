use crate::ids::SPINNING_WHEEL_KICK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spinning Wheel Kick: Target creature you control deals damage equal to its power to each of X target creatures and/or planeswalkers.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPINNING_WHEEL_KICK, "Spinning Wheel Kick", "{X}{X}{G}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            // Rule 601.2c: exactly X targets for the second word; the
            // creature of the first may be one of them (a separate word, 115.3).
            TargetSpec::object(ObjectFilter::creature().with_type(CardType::Planeswalker))
                .exactly(Amount::X)
                .separate_word(),
        ],
        Effect::DealDamage {
            from: Objects::Target(0),
            to: DamageTo::EachTargetFrom(1),
            amount: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
        },
    )
}
