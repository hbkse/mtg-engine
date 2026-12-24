use crate::helpers::*;
use crate::ids::CRUSHER_ZENDIKON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Crusher Zendikon: Enchant land
// Enchanted land is a 4/2 red Beast creature with trample. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRUSHER_ZENDIKON,
        "Crusher Zendikon",
        "{2}{R}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Beast"]),
        set_colors: Some(vec![Color::Red]),
        set_base_pt: Some((4, 2)),
        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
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
