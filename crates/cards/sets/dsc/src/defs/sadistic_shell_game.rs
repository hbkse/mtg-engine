use crate::helpers::*;
use crate::ids::SADISTIC_SHELL_GAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sadistic Shell Game: Starting with the next opponent in turn order, each player chooses a creature you don't control. Destroy the chosen creatures.
pub fn card() -> CardDefinition {
    // Rule 101.4: the text sets the order of the choices, the opponent's
    // first, then yours.
    let chooses =
        |chooser| Effect::choose_objects(chooser, ObjectFilter::creature().opponent_controls(), 1);
    CardDefinition::sorcery(SADISTIC_SHELL_GAME, "Sadistic Shell Game", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            chooses(PlayerRef::EachOpponent).named("chosen"),
            chooses(PlayerRef::Controller).joining("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
