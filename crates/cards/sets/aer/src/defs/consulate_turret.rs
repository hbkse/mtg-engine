use crate::ids::CONSULATE_TURRET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Consulate Turret: {T}: You get {E} (an energy counter).
// {T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONSULATE_TURRET, "Consulate Turret", "{3}")
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::energy(PlayerRef::Controller, 1))
                .with_text("{T}: You get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(3)],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(2, 0),
            )
            .with_text("{T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or planeswalker."),
        )
}
