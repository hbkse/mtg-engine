use crate::helpers::*;
use crate::ids::UNQUESTIONED_AUTHORITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Unquestioned Authority: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature has protection from creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNQUESTIONED_AUTHORITY,
        "Unquestioned Authority",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this Aura enters, draw a card."),
    )
    .with_ability(attached_has(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
    )))
}
