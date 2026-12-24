use crate::helpers::*;
use crate::ids::CHROME_COMPANION;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chrome Companion: Whenever this creature becomes tapped, you gain 1 life.
// {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROME_COMPANION, "Chrome Companion", "{2}", &["Dog"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever this creature becomes tapped, you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text(
                "{2}, {T}: Put target card from a graveyard on the bottom of its owner's library.",
            ),
        )
}
