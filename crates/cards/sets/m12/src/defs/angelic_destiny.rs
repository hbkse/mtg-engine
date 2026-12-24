use crate::helpers::*;
use crate::ids::ANGELIC_DESTINY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Angelic Destiny: Enchant creature. Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its other types. When enchanted creature dies, return this card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ANGELIC_DESTINY,
        "Angelic Destiny",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Angel"]),
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When enchanted creature dies, return this card to its owner's hand."),
    )
}
