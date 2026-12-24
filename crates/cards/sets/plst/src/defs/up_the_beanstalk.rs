use crate::ids::UP_THE_BEANSTALK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Up the Beanstalk: When this enchantment enters and whenever you cast a spell with mana value 5 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UP_THE_BEANSTALK, "Up the Beanstalk", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this enchantment enters and whenever you cast a spell with mana value 5 or greater, draw a card."),
    )
}
