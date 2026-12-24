use crate::helpers::*;
use crate::ids::RAKDOS_THE_DEFILER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Rakdos the Defiler: Flying, trample
// Whenever Rakdos attacks, sacrifice half the non-Demon permanents you control, rounded up.
// Whenever Rakdos deals combat damage to a player, that player sacrifices half the non-Demon permanents they control of their choice, rounded up.
pub fn card() -> CardDefinition {
    let non_demon = || ObjectFilter::permanent().except(ObjectFilter::permanent().subtype("Demon"));
    let half = |filter: ObjectFilter| Amount::Half {
        of: Box::new(count(filter)),
        round_up: true,
    };
    CardDefinition::creature(
        RAKDOS_THE_DEFILER,
        "Rakdos the Defiler",
        "{2}{B}{B}{R}{R}",
        &["Demon"],
        7,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: non_demon(),
                count: half(non_demon().you_control()),
            },
        )
        .with_text("Whenever Rakdos attacks, sacrifice half the non-Demon permanents you control, rounded up."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: non_demon(),
                count: half(non_demon().controlled_by(ControllerFilter::TriggeringPlayer)),
            },
        )
        .with_text("Whenever Rakdos deals combat damage to a player, that player sacrifices half the non-Demon permanents they control of their choice, rounded up."),
    )
}
