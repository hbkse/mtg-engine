use crate::helpers::*;
use crate::ids::CANAL_DREDGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Canal Dredger: Draft this card face up.
// Each player passes the last card from each booster pack to a player who drafted a card named Canal Dredger.
// {T}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Draft this card face up. Each player passes the last card
    // from each booster pack to a player who drafted a card named Canal
    // Dredger." never applied.
    CardDefinition::creature(CANAL_DREDGER, "Canal Dredger", "{4}", &["Construct"], 1, 5)
        .also_type(CardType::Artifact)
        .with_ability(refers_to_the_draft())
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{T}: Put target card from your graveyard on the bottom of your library."),
        )
}
