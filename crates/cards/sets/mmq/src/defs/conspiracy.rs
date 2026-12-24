use crate::helpers::*;
use crate::ids::CONSPIRACY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Conspiracy: As this enchantment enters, choose a creature type.
// Creatures you control are the chosen type. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
pub fn card() -> CardDefinition {
    // Rules 205.1b, 613.1d: one static per place the objects can be.
    let are_chosen = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                lose_all_creature_types: true,
                add_chosen_type: true,
                ..Default::default()
            },
        })
    };
    CardDefinition::enchantment(CONSPIRACY, "Conspiracy", "{3}{B}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(are_chosen(creatures_you_control()))
        .with_ability(are_chosen(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        ))
        // Rule 108.2: a spell on the stack cast from a card you own is a
        // creature card you own that isn't on the battlefield.
        .with_ability(are_chosen(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_own()
                .represented_by_card(),
        ))
        .with_ability(are_chosen(
            ObjectFilter::card_in_hand()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_chosen(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_chosen(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(are_chosen(
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .you_own(),
        ))
}
