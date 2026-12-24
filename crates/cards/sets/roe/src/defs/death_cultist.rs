use crate::helpers::*;
use crate::ids::DEATH_CULTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death Cultist: Sacrifice this creature: Target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_CULTIST,
        "Death Cultist",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Sacrifice this creature: Target player loses 1 life and you gain 1 life."),
    )
}
