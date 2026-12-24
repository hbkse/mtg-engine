use crate::helpers::*;
use crate::ids::ORATOR_OF_OJUTAI;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Orator of Ojutai: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// Defender, flying
// When this creature enters, if you revealed a Dragon card or controlled a Dragon as you cast this spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORATOR_OF_OJUTAI,
        "Orator of Ojutai",
        "{1}{W}",
        &["Bird", "Monk"],
        0,
        4,
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
        ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
    )))
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Any(vec![
                Condition::AdditionalCostPaid,
                Condition::WhenCast(Box::new(you_control_one(
                    ObjectFilter::permanent().subtype("Dragon"),
                ))),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you revealed a Dragon card or controlled a Dragon as you cast this spell, draw a card."),
    )
}
