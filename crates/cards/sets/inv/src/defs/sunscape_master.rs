use crate::helpers::*;
use crate::ids::SUNSCAPE_MASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sunscape Master: {G}{G}, {T}: Creatures you control get +2/+2 until end of turn.
// {U}{U}, {T}: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSCAPE_MASTER,
        "Sunscape Master",
        "{2}{W}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}"), Cost::Tap],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("{G}{G}, {T}: Creatures you control get +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}{U}, {T}: Return target creature to its owner's hand."),
    )
}
