use crate::ids::TRAVERSE_ETERNITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Traverse Eternity: Draw cards equal to the greatest mana value among historic permanents you control. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAVERSE_ETERNITY, "Traverse Eternity", "{2}{U}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().historic().you_control()),
                what: Aggregate::GreatestManaValue,
            },
        },
    )
}
