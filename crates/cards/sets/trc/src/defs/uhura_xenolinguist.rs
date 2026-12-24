use crate::helpers::ice_age::may_pay;
use crate::ids::UHURA_XENOLINGUIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Uhura, Xenolinguist: Whenever a non-Human creature enters, you may pay {1}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UHURA_XENOLINGUIST,
        "Uhura, Xenolinguist",
        "{4}{U}",
        &["Human", "Officer"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().not_subtype("Human")),
            vec![],
            may_pay("{1}", Effect::draw(1)),
        )
        .with_text(
            "Whenever a non-Human creature enters, you may pay {1}. If you do, draw a card.",
        ),
    )
}
