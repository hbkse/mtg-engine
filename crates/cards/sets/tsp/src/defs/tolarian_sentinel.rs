use crate::helpers::*;
use crate::ids::TOLARIAN_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tolarian Sentinel: Flying
// {U}, {T}, Discard a card: Return target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLARIAN_SENTINEL,
        "Tolarian Sentinel",
        "{3}{U}",
        &["Human", "Spellshaper"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{U}, {T}, Discard a card: Return target permanent you control to its owner's hand.",
        ),
    )
}
