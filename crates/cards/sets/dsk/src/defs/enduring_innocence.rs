use crate::helpers::*;
use crate::ids::ENDURING_INNOCENCE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Enduring Innocence: Lifelink
// Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn.
// When Enduring Innocence dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_INNOCENCE,
        "Enduring Innocence",
        "{1}{W}{W}",
        &["Sheep", "Glimmer"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::enters(
                creatures_you_control().other().max_power(2),
            )),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more other creatures you control with power 2 or less enter, draw a card. This ability triggers only once each turn."),
    )
    .with_ability(enduring_return(
        "When Enduring Innocence dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment.",
    ))
}
