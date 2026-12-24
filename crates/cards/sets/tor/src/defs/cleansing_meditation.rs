use crate::helpers::*;
use crate::ids::CLEANSING_MEDITATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cleansing Meditation: Destroy all enchantments.
// Threshold — If there are seven or more cards in your graveyard, instead destroy all enchantments, then return all cards in your graveyard destroyed this way to the battlefield.
pub fn card() -> CardDefinition {
    let all = || {
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        ))
    };
    CardDefinition::sorcery(CLEANSING_MEDITATION, "Cleansing Meditation", "{1}{W}{W}").spell(
        vec![],
        Effect::if_else(
            threshold(),
            Effect::seq(vec![
                all().named("destroyed"),
                Effect::put_onto_battlefield(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .among(Objects::named("destroyed")),
                )),
            ]),
            all(),
        ),
    )
}
