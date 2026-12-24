use crate::helpers::*;
use crate::ids::SUNKEN_PALACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Sunken Palace: This land enters tapped.
// {T}: Add {U}.
// {1}{U}, {T}, Exile seven cards from your graveyard: Add {U}. When you spend this mana to cast a spell or activate an ability, copy that spell or ability. You may choose new targets for the copy. (Mana abilities can't be copied.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNKEN_PALACE, "Sunken Palace")
        .with_subtypes(&["Cave"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(mana_ability(
            vec![
                mana("{1}{U}"),
                Cost::Tap,
                Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 7),
            ],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                restriction: None,
                rider: Some(ManaRider::WhenSpent {
                    spells: ObjectFilter::spell(),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    on_ability: Some(Box::new(Effect::CopyAbility {
                        target: Objects::Triggering,
                    })),
                    this_turn: false,
                }),
                persistent: false,
            },
        ))
}
