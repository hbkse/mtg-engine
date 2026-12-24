use crate::ids::LEERING_EMBLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leering Emblem: Whenever you cast a spell, equipped creature gets +2/+2 until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LEERING_EMBLEM, "Leering Emblem", "{2}", "{2}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            // The bonus goes to the creature it's attached to as this resolves.
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("Whenever you cast a spell, equipped creature gets +2/+2 until end of turn."),
    )
}
