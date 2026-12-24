use crate::ids::KOR_FIREWALKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kor Firewalker: Protection from red
// Whenever a player casts a red spell, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_FIREWALKER,
        "Kor Firewalker",
        "{W}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever a player casts a red spell, you may gain 1 life."),
    )
}
