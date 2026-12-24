use crate::helpers::*;
use crate::ids::GUARDIAN_ZENDIKON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Guardian Zendikon: Enchant land
// Enchanted land is a 2/6 white Wall creature with defender. It's still a land.
// When enchanted land dies, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GUARDIAN_ZENDIKON,
        "Guardian Zendikon",
        "{2}{W}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![CardType::Creature],
        add_subtypes: strings(&["Wall"]),
        set_colors: Some(vec![Color::White]),
        set_base_pt: Some((2, 6)),
        add_abilities: vec![Ability::Keyword(Keyword::Defender)],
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
