use crate::helpers::*;
use crate::ids::SMOKE_TELLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smoke Teller: {1}{U}: Look at target face-down creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOKE_TELLER,
        "Smoke Teller",
        "{1}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(ObjectFilter::creature().face_down(true))],
            Effect::LookAt {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
            },
        )
        .with_text("{1}{U}: Look at target face-down creature."),
    )
}
