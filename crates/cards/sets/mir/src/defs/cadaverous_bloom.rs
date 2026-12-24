use crate::helpers::*;
use crate::ids::CADAVEROUS_BLOOM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Cadaverous Bloom: Exile a card from your hand: Add {B}{B} or {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CADAVEROUS_BLOOM, "Cadaverous Bloom", "{3}{B}{G}").with_ability(
        mana_ability(
            vec![Cost::exile_cards(ObjectFilter::card_in_hand().you_own(), 1)],
            Effect::produce(ManaProduce::Choice {
                options: vec![ManaType::Black, ManaType::Green],
                count: 2,
            }),
        ),
    )
}
