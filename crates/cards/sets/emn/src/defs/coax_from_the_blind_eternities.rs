use crate::ids::COAX_FROM_THE_BLIND_ETERNITIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Coax from the Blind Eternities: You may reveal an Eldrazi card you own from outside the game or choose a face-up Eldrazi card you own in exile. Put that card into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        COAX_FROM_THE_BLIND_ETERNITIES,
        "Coax from the Blind Eternities",
        "{2}{U}",
    )
    .spell(
        vec![],
        Effect::from_outside_game_to_hand(ObjectFilter::card_outside_the_game().subtype("Eldrazi"))
            .or_choose(ObjectFilter::card_in_exile().you_own().subtype("Eldrazi")),
    )
}
