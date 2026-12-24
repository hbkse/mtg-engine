use crate::ids::SETESSAN_TRAINING;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Setessan Training: Enchant creature you control
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+0 and has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SETESSAN_TRAINING,
        "Setessan Training",
        "{1}{G}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
