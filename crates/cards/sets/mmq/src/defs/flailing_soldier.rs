use crate::helpers::*;
use crate::ids::FLAILING_SOLDIER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flailing Soldier: {1}: This creature gets +1/+1 until end of turn. Any player may activate this ability.
// {1}: This creature gets -1/-1 until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAILING_SOLDIER,
        "Flailing Soldier",
        "{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(any_player_pump(
        1,
        "{1}: This creature gets +1/+1 until end of turn. Any player may activate this ability.",
    ))
    .with_ability(any_player_pump(
        -1,
        "{1}: This creature gets -1/-1 until end of turn. Any player may activate this ability.",
    ))
}

// Rule 602.1b: any player may activate it and pays its cost.
fn any_player_pump(n: i32, text: &str) -> Ability {
    Ability::Activated(ActivatedAbility {
        activator: Activator::AnyPlayer,
        ..ActivatedAbility::new(vec![mana("{1}")], vec![], Effect::pump_self(n, n))
    })
    .with_text(text)
}
