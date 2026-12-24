use crate::ids::PACK_HUNT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pack Hunt: Search your library for up to three cards with the same name as target creature, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PACK_HUNT, "Pack Hunt", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::search_library(
            ObjectFilter::card_in_library().same_name_as_target(0),
            3,
            CardDestination::Hand,
        ),
    )
}
