use crate::ids::RAFFINES_SILENCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raffine's Silencer: When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// When this creature dies, target creature an opponent controls gets -X/-X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    // Last known information (608.2h): X is its power as it died.
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        RAFFINES_SILENCER,
        "Raffine's Silencer",
        "{2}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(x()), -1),
                toughness: Amount::Scaled(Box::new(x()), -1),
            },
        )
        .with_text("When this creature dies, target creature an opponent controls gets -X/-X until end of turn, where X is this creature's power."),
    )
}
