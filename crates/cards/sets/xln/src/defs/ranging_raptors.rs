use crate::helpers::*;
use crate::ids::RANGING_RAPTORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ranging Raptors: Enrage — Whenever this creature is dealt damage, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANGING_RAPTORS,
        "Ranging Raptors",
        "{2}{G}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
            },
        )
        .with_text("Enrage — Whenever this creature is dealt damage, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
