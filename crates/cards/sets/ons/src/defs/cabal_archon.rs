use crate::helpers::*;
use crate::ids::CABAL_ARCHON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cabal Archon: {B}, Sacrifice a Cleric: Target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_ARCHON,
        "Cabal Archon",
        "{2}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), sacrifice_a("Cleric")],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("{B}, Sacrifice a Cleric: Target player loses 2 life and you gain 2 life."),
    )
}
