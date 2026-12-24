use crate::helpers::*;
use crate::ids::KOTHOPHED_SOUL_HOARDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Kothophed, Soul Hoarder: Flying
// Whenever a permanent owned by another player is put into a graveyard from the battlefield, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOTHOPHED_SOUL_HOARDER,
        "Kothophed, Soul Hoarder",
        "{4}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().owned_by(ControllerFilter::Opponent),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever a permanent owned by another player is put into a graveyard from the battlefield, you draw a card and you lose 1 life."),
    )
}
