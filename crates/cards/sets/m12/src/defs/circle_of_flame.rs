use crate::ids::CIRCLE_OF_FLAME;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Circle of Flame: Whenever a creature without flying attacks you or a planeswalker you control, this enchantment deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_FLAME, "Circle of Flame", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .without_keyword(Keyword::Flying)
                    .attacking_you_or_your_planeswalker(),
            ),
            vec![],
            Effect::damage(1, That::Triggering),
        )
        .with_text("Whenever a creature without flying attacks you or a planeswalker you control, this enchantment deals 1 damage to that creature."),
    )
}
