use crate::helpers::*;
use crate::ids::VASTWOOD_ZENDIKON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Vastwood Zendikon: Enchant land
// Enchanted land is a 6/4 green Elemental creature. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VASTWOOD_ZENDIKON,
        "Vastwood Zendikon",
        "{4}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Elemental"]),
        set_base_pt: Some((6, 4)),
        set_colors: Some(vec![Color::Green]),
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
