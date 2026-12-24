use crate::helpers::*;
use crate::ids::PHYRESIS_OUTBREAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Phyresis Outbreak: Each opponent gets a poison counter. Then each creature your opponents control gets -1/-1 until end of turn for each poison counter its controller has.
pub fn card() -> CardDefinition {
    let each_poison_counter =
        || Amount::Scaled(Box::new(Amount::poison_counters(PlayerRef::ThatPlayer)), -1);
    CardDefinition::sorcery(PHYRESIS_OUTBREAK, "Phyresis Outbreak", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::poison_counters(PlayerRef::EachOpponent, 1),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().controlled_by_that_player()),
                    power: each_poison_counter(),
                    toughness: each_poison_counter(),
                }),
            },
        ]),
    )
}
