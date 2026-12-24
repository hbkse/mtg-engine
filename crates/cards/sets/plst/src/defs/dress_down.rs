use crate::ids::DRESS_DOWN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dress Down: Flash
// When this enchantment enters, draw a card.
// Creatures lose all abilities.
// At the beginning of the end step, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRESS_DOWN, "Dress Down", "{1}{U}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        // Rule 613.1f: abilities granted later (613.7) aren't lost.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                ..Default::default()
            },
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of the end step, sacrifice this enchantment."),
        )
}
