use crate::helpers::*;
use crate::ids::SPELL_CRUMPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CounteredDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spell Crumple: Counter target spell. If that spell is countered this way, put it on the bottom of its owner's library instead of into that player's graveyard. Put Spell Crumple on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_CRUMPLE, "Spell Crumple", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::CounterInstead {
                target: 0,
                spells: ObjectFilter::spell(),
                to: CounteredDestination::BottomOfLibrary,
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
