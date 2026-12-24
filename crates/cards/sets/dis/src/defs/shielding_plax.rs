use crate::ids::SHIELDING_PLAX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shielding Plax: ({G/U} can be paid with either {G} or {U}.)
// Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature can't be the target of spells or abilities your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIELDING_PLAX,
        "Shielding Plax",
        "{2}{G/U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached(),
        spells: Some(ObjectFilter::spell().opponent_controls()),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
    }))
}
