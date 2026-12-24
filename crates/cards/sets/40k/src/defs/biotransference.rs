use crate::helpers::*;
use crate::ids::BIOTRANSFERENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Biotransference: Creatures you control are artifacts in addition to their other types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.
// Whenever you cast an artifact spell, you lose 1 life and create a 2/2 black Necron Warrior artifact creature token.
pub fn card() -> CardDefinition {
    // Rules 613.1d / 205.1b: one static ability per place the objects can be.
    let are_artifacts = |filter: ObjectFilter| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: filter.with_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Artifact],
                ..Default::default()
            },
        })
    };
    CardDefinition::enchantment(BIOTRANSFERENCE, "Biotransference", "{2}{B}{B}")
        .with_ability(are_artifacts(ObjectFilter::permanent().you_control()))
        .with_ability(are_artifacts(ObjectFilter::spell().you_control()))
        // Rule 108.2: a spell cast from a card you own is a creature card you own
        // that isn't on the battlefield, whoever controls it.
        .with_ability(are_artifacts(
            ObjectFilter::spell().you_own().represented_by_card(),
        ))
        .with_ability(are_artifacts(ObjectFilter::card_in_hand().you_own()))
        .with_ability(are_artifacts(ObjectFilter::card_in_library().you_own()))
        .with_ability(are_artifacts(ObjectFilter::card_in_graveyard().you_own()))
        .with_ability(are_artifacts(ObjectFilter::card_in_exile().you_own()))
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().with_type(CardType::Artifact),
                ),
                vec![],
                Effect::seq(vec![
                    lose(1, PlayerRef::Controller),
                    Effect::create_tokens(token("40k", token_ids::NECRON_WARRIOR), 1),
                ]),
            )
            .with_text("Whenever you cast an artifact spell, you lose 1 life and create a 2/2 black Necron Warrior artifact creature token."),
        )
}
