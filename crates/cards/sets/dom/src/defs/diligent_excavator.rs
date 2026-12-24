use crate::helpers::*;
use crate::ids::DILIGENT_EXCAVATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Diligent Excavator: Whenever you cast a historic spell, target player mills two cards. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DILIGENT_EXCAVATOR,
        "Diligent Excavator",
        "{1}{U}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever you cast a historic spell, target player mills two cards."),
    )
}
