use crate::helpers::*;
use crate::ids::SALLY_SPARROW;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Sally Sparrow: You may cast creature spells as though they had flash.
// Whenever one or more other creatures you control leave the battlefield, investigate. This ability triggers only once each turn. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALLY_SPARROW,
        "Sally Sparrow",
        "{2}{W}{U}",
        &["Human", "Detective"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
    }))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::leaves_battlefield(
                creatures_you_control().other(),
            )),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever one or more other creatures you control leave the battlefield, investigate. This ability triggers only once each turn."),
    )
}
