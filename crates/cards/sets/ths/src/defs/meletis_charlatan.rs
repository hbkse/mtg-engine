use crate::helpers::*;
use crate::ids::MELETIS_CHARLATAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Meletis Charlatan: {2}{U}, {T}: The controller of target instant or sorcery spell copies it. That player may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELETIS_CHARLATAN,
        "Meletis Charlatan",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            Effect::CopySpellBy {
                spell: Objects::Target(0),
                copier: PlayerRef::ControllerOfTarget(0),
            },
        )
        .with_text("{2}{U}, {T}: The controller of target instant or sorcery spell copies it. That player may choose new targets for the copy."),
    )
}
