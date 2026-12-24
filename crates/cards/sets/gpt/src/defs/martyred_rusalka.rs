use crate::helpers::*;
use crate::ids::MARTYRED_RUSALKA;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Martyred Rusalka: {W}, Sacrifice a creature: Target creature can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARTYRED_RUSALKA,
        "Martyred Rusalka",
        "{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantAttack),
        )
        .with_text("{W}, Sacrifice a creature: Target creature can't attack this turn."),
    )
}
