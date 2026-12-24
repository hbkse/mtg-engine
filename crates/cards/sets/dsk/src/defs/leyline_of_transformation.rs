use crate::helpers::*;
use crate::ids::LEYLINE_OF_TRANSFORMATION;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Leyline of Transformation: If this card is in your opening hand, you may begin the game with it on the battlefield.
// As this enchantment enters, choose a creature type.
// Creatures you control are the chosen type in addition to their other types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
pub fn card() -> CardDefinition {
    // Rules 205.3m, 613.1d: one static per place the objects can be.
    let is_chosen_type = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        })
    };
    CardDefinition::enchantment(
        LEYLINE_OF_TRANSFORMATION,
        "Leyline of Transformation",
        "{2}{U}{U}",
    )
    .with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(is_chosen_type(creatures_you_control()))
    .with_ability(is_chosen_type(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_control(),
    ))
    // Rule 108.2: a spell on the stack cast from a card you own is a
    // creature card you own that isn't on the battlefield, whoever controls
    // it.
    .with_ability(is_chosen_type(
        ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_own()
            .represented_by_card(),
    ))
    .with_ability(is_chosen_type(
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .you_own(),
    ))
    .with_ability(is_chosen_type(
        ObjectFilter::card_in_library()
            .with_type(CardType::Creature)
            .you_own(),
    ))
    .with_ability(is_chosen_type(
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .you_own(),
    ))
    .with_ability(is_chosen_type(
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .you_own(),
    ))
}
