use crate::helpers::*;
use crate::ids::GALVANIC_GIANT_STORM_READING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galvanic Giant: Whenever you cast a spell with mana value 5 or greater, tap target creature an opponent controls and put a stun counter on it.
// // Storm Reading: Draw four cards, then discard two cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALVANIC_GIANT_STORM_READING,
        "Galvanic Giant",
        "{3}{U}",
        &["Giant", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, tap target creature an opponent controls and put a stun counter on it."),
    )
    .with_adventure(
        CardDefinition::instant(GALVANIC_GIANT_STORM_READING, "Storm Reading", "{5}{U}{U}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], Effect::seq(vec![Effect::draw(4), discard(2)])),
    )
}
