use crate::helpers::*;
use crate::ids::LOST_DAYS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lost Days: The owner of target creature or enchantment puts it into their library second from the top or on the bottom. You create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOST_DAYS, "Lost Days", "{4}{U}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Creature, Enchantment]),
            )],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
                },
                create_clue(),
            ]),
        )
}
