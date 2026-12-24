use crate::helpers::*;
use crate::ids::AZORIUS_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Azorius Charm: Choose one —
// • Creatures you control gain lifelink until end of turn.
// • Draw a card.
// • Put target attacking or blocking creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AZORIUS_CHARM, "Azorius Charm", "{W}{U}").modal(vec![
        (
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Lifelink,
            ),
        ),
        (vec![], Effect::draw(1)),
        (
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        ),
    ])
}
