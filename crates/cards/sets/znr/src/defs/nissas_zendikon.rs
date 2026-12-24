use crate::helpers::*;
use crate::ids::NISSAS_ZENDIKON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nissa's Zendikon: Enchant land
// Enchanted land is a 4/4 Elemental creature with reach and haste. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NISSAS_ZENDIKON,
        "Nissa's Zendikon",
        "{3}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Elemental"]),
        set_base_pt: Some((4, 4)),
        add_abilities: vec![
            Ability::Keyword(Keyword::Reach),
            Ability::Keyword(Keyword::Haste),
        ],
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("When enchanted land dies, return that card to its owner's hand."),
    )
}
