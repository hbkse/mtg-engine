use crate::helpers::*;
use crate::ids::ZOYOWAS_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Zoyowa's Justice: The owner of target artifact or creature with mana value 1 or greater shuffles it into their library. Then that player discovers X, where X is its mana value. (They exile cards from the top of their library until they exile a nonland card with that mana value or less. They cast it without paying its mana cost or put it into their hand. They put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZOYOWAS_JUSTICE, "Zoyowa's Justice", "{1}{R}").spell(
        vec![TargetSpec::object(artifact_or_creature().min_mana_value(1))],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
            // Rule 701.57a: that player discovers, from their own library;
            // X is the permanent's mana value as it last existed (608.2h).
            Effect::discover(
                PlayerRef::OwnerOfTarget(0),
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
