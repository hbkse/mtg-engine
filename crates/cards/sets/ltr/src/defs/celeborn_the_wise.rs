use crate::ids::CELEBORN_THE_WISE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Celeborn the Wise: Whenever you attack with one or more Elves, scry 1.
// Whenever you scry, Celeborn gets +1/+1 until end of turn for each card looked at while scrying this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELEBORN_THE_WISE,
        "Celeborn the Wise",
        "{3}{G}",
        &["Elf", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Elf"), 1),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever you attack with one or more Elves, scry 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::EventAmount,
                toughness: Amount::EventAmount,
            },
        )
        .with_text("Whenever you scry, Celeborn gets +1/+1 until end of turn for each card looked at while scrying this way."),
    )
}
