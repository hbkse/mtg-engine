use crate::ids::SHELTERING_BOUGHS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sheltering Boughs: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+3.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHELTERING_BOUGHS,
        "Sheltering Boughs",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(3),
    }))
}
