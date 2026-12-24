use crate::ids::STUNTED_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stunted Growth: Target player chooses three cards from their hand and puts them on top of their library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STUNTED_GROWTH, "Stunted Growth", "{3}{G}{G}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Target(0),
                ObjectFilter::card_in_hand().controlled_by_target(0),
                3,
            )
            .named("chosen"),
            Effect::performed_by(
                PlayerRef::Target(0),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ),
        ]),
    )
}
