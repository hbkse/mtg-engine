use crate::helpers::*;
use crate::ids::VRAAN_EXECUTIONER_THANE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Vraan, Executioner Thane: Whenever one or more other creatures you control die, each opponent loses 2 life and you gain 2 life. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRAAN_EXECUTIONER_THANE,
        "Vraan, Executioner Thane",
        "{1}{B}",
        &["Phyrexian", "Vampire"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::dies(creatures_you_control().other())),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::EachOpponent),
                Effect::gain_life(2),
            ]),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever one or more other creatures you control die, each opponent loses 2 life and you gain 2 life. This ability triggers only once each turn."),
    )
}
