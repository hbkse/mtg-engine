use crate::helpers::*;
use crate::ids::DRACONIC_DESTINY;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Draconic Destiny: Enchant creature
// Enchanted creature gets +1/+1 and has flying, haste, and "{1}: This creature gets +1/+0 until end of turn." It's a Dragon in addition to its other types.
// When enchanted creature dies, return this card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRACONIC_DESTINY,
        "Draconic Destiny",
        "{1}{R}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 0))
                .with_text("{1}: This creature gets +1/+0 until end of turn."),
        ),
    }))
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Dragon"]),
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
