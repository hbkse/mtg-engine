use crate::helpers::*;
use crate::ids::WIND_ZENDIKON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Wind Zendikon: Enchant land
// Enchanted land is a 2/2 blue Elemental creature with flying. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WIND_ZENDIKON,
        "Wind Zendikon",
        "{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Elemental"]),
        set_base_pt: Some((2, 2)),
        set_colors: Some(vec![Color::Blue]),
        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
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
