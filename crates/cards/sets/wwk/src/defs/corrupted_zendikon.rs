use crate::helpers::*;
use crate::ids::CORRUPTED_ZENDIKON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Corrupted Zendikon: Enchant land
// Enchanted land is a 3/3 black Ooze creature. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CORRUPTED_ZENDIKON,
        "Corrupted Zendikon",
        "{1}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Ooze"]),
        set_base_pt: Some((3, 3)),
        set_colors: Some(vec![Color::Black]),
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
