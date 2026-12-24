use crate::ids::MODERATION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Moderation: You can't cast more than one spell each turn.
// Whenever you cast a spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MODERATION, "Moderation", "{1}{W}{U}")
        // Rules 601.2i / 101.2: spells cast before it entered count.
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::You,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a spell, draw a card."),
        )
}
