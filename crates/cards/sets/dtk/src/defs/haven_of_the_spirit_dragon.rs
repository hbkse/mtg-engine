use crate::helpers::*;
use crate::ids::HAVEN_OF_THE_SPIRIT_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Haven of the Spirit Dragon: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Dragon creature spell.
// {2}, {T}, Sacrifice this land: Return target Dragon creature card or Ugin planeswalker card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAVEN_OF_THE_SPIRIT_DRAGON, "Haven of the Spirit Dragon")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice { options: all_colors(), count: 1 },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature).subtype("Dragon")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature).subtype("Dragon"),
                    ObjectFilter::card_in_graveyard().with_type(CardType::Planeswalker).subtype("Ugin"),
                ]))],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this land: Return target Dragon creature card or Ugin planeswalker card from your graveyard to your hand."),
        )
}
