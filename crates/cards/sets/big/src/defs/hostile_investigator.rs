use crate::helpers::*;
use crate::ids::HOSTILE_INVESTIGATOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hostile Investigator: When this creature enters, target opponent discards a card.
// Whenever one or more players discard one or more cards, investigate. This ability triggers only once each turn. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOSTILE_INVESTIGATOR,
        "Hostile Investigator",
        "{3}{B}",
        &["Ogre", "Rogue", "Detective"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target opponent discards a card."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::DiscardsOneOrMore { who: Who::Any },
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever one or more players discard one or more cards, investigate. This ability triggers only once each turn."),
    )
}
