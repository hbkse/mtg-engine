use crate::ids::ZADAS_COMMANDO;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Zada's Commando: First strike
// Cohort — {T}, Tap an untapped Ally you control: This creature deals 1 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZADAS_COMMANDO,
        "Zada's Commando",
        "{1}{R}",
        &["Goblin", "Archer", "Ally"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::creature()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(), 1),
            ],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::damage(1, 0),
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: This creature deals 1 damage to target opponent or planeswalker."),
    )
}
