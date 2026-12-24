use crate::ids::DREAM_HALLS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Dream Halls: Rather than pay the mana cost for a spell, its controller may discard a card that shares a color with that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DREAM_HALLS, "Dream Halls", "{3}{U}{U}").with_ability(
        Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any),
            cost: ManaCost::default(),
            once_each_turn: false,
            casters: Who::Any,
            x_is: None,
            // "This" is the spell.
            other: vec![Cost::DiscardMatching(ObjectFilter::card_in_hand().shares(
                SharedQuality::Color,
                ObjectFilter::in_zone(FilterZone::Any).this(),
            ))],
            as_though_flash: false,
        }),
    )
}
