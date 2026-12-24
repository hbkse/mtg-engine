use crate::helpers::*;
use crate::ids::ACADEMY_WALL;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;

// Academy Wall: Defender
// Whenever you cast an instant or sorcery spell, you may draw a card. If you do, discard a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACADEMY_WALL, "Academy Wall", "{2}{U}", &["Wall"], 0, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered_once_per_turn(
                you_cast_instant_or_sorcery(),
                vec![],
                may_draw_then_discard(),
            )
            .with_text("Whenever you cast an instant or sorcery spell, you may draw a card. If you do, discard a card. This ability triggers only once each turn."),
        )
}
