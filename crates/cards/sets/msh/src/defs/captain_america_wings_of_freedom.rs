use crate::ids::CAPTAIN_AMERICA_WINGS_OF_FREEDOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Captain America, Wings of Freedom: Flying, first strike, ward {1}
// Whenever Captain America attacks, each other Hero you control gets +X/+X until end of turn, where X is Captain America's toughness.
pub fn card() -> CardDefinition {
    let toughness = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Toughness,
    };
    CardDefinition::creature(
        CAPTAIN_AMERICA_WINGS_OF_FREEDOM,
        "Captain America, Wings of Freedom",
        "{2}{W}",
        &["Human", "Soldier", "Hero"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::permanent().subtype("Hero").you_control().other(),
                ),
                power: toughness.clone(),
                toughness,
            },
        )
        .with_text("Whenever Captain America attacks, each other Hero you control gets +X/+X until end of turn, where X is Captain America's toughness."),
    )
}
