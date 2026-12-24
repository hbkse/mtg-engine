use crate::ids::ENERGY_TAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Energy Tap: Tap target untapped creature you control. If you do, add an amount of {C} equal to that creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENERGY_TAP, "Energy Tap", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().you_control().tapped(false),
        )],
        // "If you do": only if it's still untapped to be tapped now.
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().tapped(false),
            },
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Colorless],
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                }),
            ]),
        ),
    )
}
