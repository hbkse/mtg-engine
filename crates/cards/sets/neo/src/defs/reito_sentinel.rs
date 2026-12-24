use crate::helpers::*;
use crate::ids::REITO_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reito Sentinel: Defender
// When this creature enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)
// {3}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REITO_SENTINEL, "Reito Sentinel", "{3}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("When this creature enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{3}: Put target card from a graveyard on the bottom of its owner's library."),
        )
}
