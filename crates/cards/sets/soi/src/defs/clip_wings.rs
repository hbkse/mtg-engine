use crate::ids::CLIP_WINGS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Clip Wings: Each opponent sacrifices a creature of their choice with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLIP_WINGS, "Clip Wings", "{1}{G}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            count: Amount::Fixed(1),
        },
    )
}
