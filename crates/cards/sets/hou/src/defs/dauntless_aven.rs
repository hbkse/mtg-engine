use crate::helpers::*;
use crate::ids::DAUNTLESS_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dauntless Aven: Flying
// Whenever this creature attacks, untap target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_AVEN,
        "Dauntless Aven",
        "{2}{W}",
        &["Bird", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap target creature you control."),
    )
}
