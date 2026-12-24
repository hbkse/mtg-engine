use crate::ids::THUNDEROUS_MIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thunderous Might: Enchant creature
// Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        THUNDEROUS_MIGHT,
        "Thunderous Might",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Devotion(vec![Color::Red]),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)"),
    )
}
