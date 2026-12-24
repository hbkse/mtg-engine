use crate::helpers::*;
use crate::ids::BALANCING_ACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Balancing Act: Each player chooses a number of permanents they control equal to the number of permanents controlled by the player who controls the fewest, then sacrifices the rest. Each player discards cards the same way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BALANCING_ACT, "Balancing Act", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            keep_the_fewest(ObjectFilter::permanent()).named("kept"),
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::permanent().other_than(Objects::named("kept"))),
                PlayerRef::EachPlayer,
            ),
            keep_the_fewest(ObjectFilter::card_in_hand()).named("held"),
            Effect::DiscardObjects(Objects::Matching(
                ObjectFilter::card_in_hand().other_than(Objects::named("held")),
            )),
        ]),
    )
}
