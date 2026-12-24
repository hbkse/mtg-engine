use crate::helpers::*;
use crate::ids::AVEN_SOULGAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aven Soulgazer: Flying
// {2}{W}: Look at target face-down creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SOULGAZER,
        "Aven Soulgazer",
        "{3}{W}{W}",
        &["Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().face_down(true))],
            Effect::LookAt {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
            },
        )
        .with_text("{2}{W}: Look at target face-down creature."),
    )
}
