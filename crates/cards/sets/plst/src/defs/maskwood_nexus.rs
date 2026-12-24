use crate::helpers::*;
use crate::ids::MASKWOOD_NEXUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Maskwood Nexus: Creatures you control are every creature type. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
// {3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling.
pub fn card() -> CardDefinition {
    // Rules 205.3m, 613.1d: one static per place the objects can be.
    let every_type = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter,
            changes: CharacteristicChanges {
                all_creature_types: true,
                ..Default::default()
            },
        })
    };
    CardDefinition::artifact(MASKWOOD_NEXUS, "Maskwood Nexus", "{4}")
        .with_ability(every_type(creatures_you_control()))
        .with_ability(every_type(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        ))
        // Rule 108.2: a spell on the stack cast from a card you own is a
        // creature card you own that isn't on the battlefield.
        .with_ability(every_type(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_own()
                .represented_by_card(),
        ))
        .with_ability(every_type(
            ObjectFilter::card_in_hand()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(every_type(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(every_type(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(every_type(
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .you_own(),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("khm", token_ids::SHAPESHIFTER_2_2_BLUE), 1),
            )
            .with_text("{3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling."),
        )
}
