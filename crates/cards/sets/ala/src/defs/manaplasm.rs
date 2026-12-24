use crate::ids::MANAPLASM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Manaplasm: Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(MANAPLASM, "Manaplasm", "{2}{G}", &["Ooze"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is that spell's mana value."),
    )
}
