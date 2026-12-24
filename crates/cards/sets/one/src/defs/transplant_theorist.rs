use crate::helpers::*;
use crate::ids::TRANSPLANT_THEORIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transplant Theorist: Whenever this creature or another artifact you control enters, you may draw a card. If you do, discard a card.
// {2}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSPLANT_THEORIST,
        "Transplant Theorist",
        "{3}{U}",
        &["Phyrexian", "Artificer"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            // The qualifier applies only to the other permanent.
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ])),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature or another artifact you control enters, you may draw a card. If you do, discard a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_control())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}: Put target card from your graveyard on the bottom of your library."),
    )
}
