use crate::helpers::*;
use crate::ids::THUNDERSCAPE_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thunderscape Apprentice: {B}, {T}: Target player loses 1 life.
// {G}, {T}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERSCAPE_APPRENTICE,
        "Thunderscape Apprentice",
        "{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{B}, {T}: Target player loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{G}, {T}: Target creature gets +1/+1 until end of turn."),
    )
}
