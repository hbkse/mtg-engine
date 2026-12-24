use crate::helpers::*;
use crate::ids::DEEM_INFERIOR;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Deem Inferior: This spell costs {1} less to cast for each card you've drawn this turn.
// The owner of target nonland permanent puts it into their library second from the top or on the bottom.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEEM_INFERIOR, "Deem Inferior", "{3}{U}")
        .with_ability(Ability::CostsLessBy(Amount::count_this_turn(
            EventFilter::drew(Who::You),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2),
            },
        )
}
