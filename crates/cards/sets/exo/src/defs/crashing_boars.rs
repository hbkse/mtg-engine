use crate::ids::CRASHING_BOARS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Crashing Boars: Whenever this creature attacks, defending player chooses an untapped creature they control. That creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRASHING_BOARS,
        "Crashing Boars",
        "{3}{G}{G}",
        &["Boar"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::DefendingPlayer,
                    ObjectFilter::creature()
                        .tapped(false)
                        .controlled_by(ControllerFilter::DefendingPlayer),
                    1,
                )
                .named("chosen"),
                Effect::must_block(Objects::named("chosen"), Objects::This),
            ]),
        )
        .with_text("Whenever this creature attacks, defending player chooses an untapped creature they control. That creature blocks this creature this turn if able."),
    )
}
