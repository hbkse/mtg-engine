use crate::helpers::*;
use crate::ids::SUNBLADE_SAMURAI;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sunblade Samurai: Vigilance (Attacking doesn't cause this creature to tap.)
// Channel — {2}, Discard this card: Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNBLADE_SAMURAI,
        "Sunblade Samurai",
        "{4}{W}",
        &["Human", "Samurai"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardThis],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                    1,
                    CardDestination::Hand,
                ),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Channel — {2}, Discard this card: Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life."),
    )
}
