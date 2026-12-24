use crate::helpers::*;
use crate::ids::SKYSWIMMER_KOI;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Skyswimmer Koi: Flying
// Whenever an artifact you control enters, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSWIMMER_KOI, "Skyswimmer Koi", "{3}{U}", &["Fish"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever an artifact you control enters, you may draw a card. If you do, discard a card."),
        )
}
