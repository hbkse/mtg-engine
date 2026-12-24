use crate::ids::VALAKUT_FIREBOAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;

// Valakut Fireboar: Whenever this creature attacks, switch its power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALAKUT_FIREBOAR,
        "Valakut Fireboar",
        "{4}{R}",
        &["Elemental", "Boar"],
        1,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text(
            "Whenever this creature attacks, switch its power and toughness until end of turn.",
        ),
    )
}
