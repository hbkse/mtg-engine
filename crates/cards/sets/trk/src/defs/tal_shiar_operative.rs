use crate::helpers::*;
use crate::ids::TAL_SHIAR_OPERATIVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tal Shiar Operative: Whenever this creature attacks, choose one —
// • Target creature you control gains deathtouch until end of turn.
// • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAL_SHIAR_OPERATIVE,
        "Tal Shiar Operative",
        "{1}{B}",
        &["Romulan", "Officer", "Spy"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_attacks(),
            None,
            vec![
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                ),
                (vec![], Effect::surveil(1)),
            ],
            false,
        )
        .with_text("Whenever this creature attacks, choose one —"),
    )
}
