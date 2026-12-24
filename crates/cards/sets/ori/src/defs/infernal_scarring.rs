use crate::ids::INFERNAL_SCARRING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Infernal Scarring: Enchant creature
// Enchanted creature gets +2/+0 and has "When this creature dies, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INFERNAL_SCARRING,
        "Infernal Scarring",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
        ),
    }))
}
