use crate::ids::BOON_OF_BOSEIJU;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boon of Boseiju: Target creature gets +X/+X until end of turn, where X is the greatest mana value among permanents you control. Untap it.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::instant(BOON_OF_BOSEIJU, "Boon of Boseiju", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
