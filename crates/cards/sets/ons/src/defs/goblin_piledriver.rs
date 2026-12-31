use crate::helpers::*;
use crate::ids::GOBLIN_PILEDRIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Goblin Piledriver: Protection from blue (This creature can't be blocked, targeted, dealt damage, or enchanted by anything blue.)
// Whenever this creature attacks, it gets +2/+0 until end of turn for each other attacking Goblin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_PILEDRIVER,
        "Goblin Piledriver",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue)))
    .with_ability(
        // Rule 608.2h: the number is counted as the ability resolves.
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: Amount::Scaled(
                Box::new(count(
                    ObjectFilter::permanent()
                        .subtype("Goblin")
                        .attacking()
                        .other(),
                )),
                2,
            ),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn for each other attacking Goblin."),
    )
}
