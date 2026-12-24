use crate::helpers::*;
use crate::ids::COSIS_RAVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cosi's Ravager: Landfall — Whenever a land you control enters, you may have this creature deal 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COSIS_RAVAGER,
        "Cosi's Ravager",
        "{3}{R}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::Optional {
                effect: Box::new(Effect::damage(1, 0)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have this creature deal 1 damage to target player or planeswalker."),
    )
}
