use crate::helpers::*;
use crate::ids::CANDLEKEEP_INSPIRATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Candlekeep Inspiration: Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards you own in exile and in your graveyard that are instant cards, are sorcery cards, and/or have an Adventure.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    // "And/or": a card that's several of these counts once.
    let counted = |zone: ObjectFilter| {
        zone.you_own().any_of(vec![
            any().any_type(&[CardType::Instant, CardType::Sorcery]),
            any().with_adventure(),
        ])
    };
    let x = || {
        count(any().any_of(vec![
            counted(ObjectFilter::card_in_exile()),
            counted(ObjectFilter::card_in_graveyard()),
        ]))
    };
    // Rules 608.2h, 611.2c: X and the creatures are fixed as it resolves.
    CardDefinition::sorcery(CANDLEKEEP_INSPIRATION, "Candlekeep Inspiration", "{4}{U}").spell(
        vec![],
        Effect::set_base_power_toughness(
            Objects::Matching(creatures_you_control()),
            x(),
            x(),
            true,
        ),
    )
}
