use crate::helpers::*;
use crate::ids::ARCANE_ADAPTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arcane Adaptation: As this enchantment enters, choose a creature type.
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
    CardDefinition::enchantment(ARCANE_ADAPTATION, "Arcane Adaptation", "{2}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(is_chosen_type(creatures_you_control()))
        .with_ability(is_chosen_type(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        ))
        // Rule 108.2: a spell on the stack cast from a card you own is a
        // creature card you own that isn't on the battlefield.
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
