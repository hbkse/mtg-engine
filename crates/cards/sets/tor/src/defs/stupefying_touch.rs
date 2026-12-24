use crate::ids::STUPEFYING_TOUCH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stupefying Touch: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature's activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STUPEFYING_TOUCH,
        "Stupefying Touch",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::abilities_cant_be_activated(),
    }))
}
