use crate::helpers::*;
use crate::ids::GOLGARI_ROTWURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golgari Rotwurm: {B}, Sacrifice a creature: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_ROTWURM,
        "Golgari Rotwurm",
        "{3}{B}{G}",
        &["Zombie", "Wurm"],
        5,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::player()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("{B}, Sacrifice a creature: Target player loses 1 life."),
    )
}
