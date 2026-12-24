use crate::helpers::*;
use crate::ids::FLOATING_DREAM_ZUBERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Floating-Dream Zubera: When this creature dies, draw a card for each Zubera that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOATING_DREAM_ZUBERA,
        "Floating-Dream Zubera",
        "{1}{U}",
        &["Zubera", "Spirit"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: zubera_died(),
        })
        .with_text("When this creature dies, draw a card for each Zubera that died this turn."),
    )
}
