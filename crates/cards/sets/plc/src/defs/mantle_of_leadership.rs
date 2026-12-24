use crate::ids::MANTLE_OF_LEADERSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mantle of Leadership: Flash
// Enchant creature
// Whenever a creature enters, enchanted creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MANTLE_OF_LEADERSHIP,
        "Mantle of Leadership",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::Pump {
                what: Objects::Attached,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a creature enters, enchanted creature gets +2/+2 until end of turn."),
    )
}
