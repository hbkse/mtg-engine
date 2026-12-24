use crate::ids::BANE_OF_BALA_GED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Bane of Bala Ged: Whenever this creature attacks, defending player exiles two permanents they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANE_OF_BALA_GED,
        "Bane of Bala Ged",
        "{7}",
        &["Eldrazi"],
        7,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // The defending player chooses which.
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::DefendingPlayer,
                    ObjectFilter::permanent().controlled_by(ControllerFilter::DefendingPlayer),
                    2,
                )
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "Whenever this creature attacks, defending player exiles two permanents they control.",
        ),
    )
}
