use crate::ids::LAT_NAMS_LEGACY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Lat-Nam's Legacy: Shuffle a card from your hand into your library. If you do, draw two cards at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAT_NAMS_LEGACY, "Lat-Nam's Legacy", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().you_own(),
                1,
            )
            .named("chosen"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::named("chosen"),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(2)),
                ]),
            ),
        ]),
    )
}
