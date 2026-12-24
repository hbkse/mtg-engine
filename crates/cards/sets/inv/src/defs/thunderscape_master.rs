use crate::helpers::*;
use crate::ids::THUNDERSCAPE_MASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thunderscape Master: {B}{B}, {T}: Target player loses 2 life and you gain 2 life.
// {G}{G}, {T}: Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERSCAPE_MASTER,
        "Thunderscape Master",
        "{2}{R}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("{B}{B}, {T}: Target player loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::activated(vec![mana("{G}{G}"), Cost::Tap], vec![], pump_team(2, 2))
            .with_text("{G}{G}, {T}: Creatures you control get +2/+2 until end of turn."),
    )
}
