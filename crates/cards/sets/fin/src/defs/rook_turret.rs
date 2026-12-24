use crate::helpers::*;
use crate::ids::ROOK_TURRET;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};

// Rook Turret: Flying
// Whenever another artifact you control enters, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOK_TURRET, "Rook Turret", "{3}{U}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    mtg_engine_core::target::ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever another artifact you control enters, you may draw a card. If you do, discard a card."),
        )
}
