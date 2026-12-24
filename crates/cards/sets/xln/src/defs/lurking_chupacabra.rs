use crate::helpers::*;
use crate::ids::LURKING_CHUPACABRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lurking Chupacabra: Whenever a creature you control explores, target creature an opponent controls gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_CHUPACABRA,
        "Lurking Chupacabra",
        "{3}{B}",
        &["Beast", "Horror"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::explores(ObjectFilter::creature().you_control()),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -2, -2),
        )
        .with_text("Whenever a creature you control explores, target creature an opponent controls gets -2/-2 until end of turn."),
    )
}
