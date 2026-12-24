use crate::helpers::*;
use crate::ids::GRAVEBORN_MUSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Graveborn Muse: At the beginning of your upkeep, you draw X cards and lose X life, where X is the number of Zombies you control.
pub fn card() -> CardDefinition {
    let zombies = || count(ObjectFilter::permanent().subtype("Zombie").you_control());
    CardDefinition::creature(
        GRAVEBORN_MUSE,
        "Graveborn Muse",
        "{2}{B}{B}",
        &["Zombie", "Spirit"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: zombies(),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: zombies(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, you draw X cards and lose X life, where X is the number of Zombies you control."),
    )
}
