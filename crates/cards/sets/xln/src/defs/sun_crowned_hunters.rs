use crate::ids::SUN_CROWNED_HUNTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sun-Crowned Hunters: Enrage — Whenever this creature is dealt damage, it deals 3 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_CROWNED_HUNTERS,
        "Sun-Crowned Hunters",
        "{4}{R}{R}",
        &["Dinosaur"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::damage(3, 0),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, it deals 3 damage to target opponent or planeswalker."),
    )
}
