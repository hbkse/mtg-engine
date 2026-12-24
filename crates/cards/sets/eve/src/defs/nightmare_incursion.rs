use crate::helpers::*;
use crate::ids::NIGHTMARE_INCURSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Nightmare Incursion: Search target player's library for up to X cards, where X is the number of Swamps you control, and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTMARE_INCURSION, "Nightmare Incursion", "{5}{B}").spell(
        vec![TargetSpec::player()],
        // Rules 701.23a / 608.2h: up to X, X counted as it resolves; 701.24a:
        // the searched library (that player's) is shuffled once.
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![Together::AtMost(count(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            ))],
        },
    )
}
