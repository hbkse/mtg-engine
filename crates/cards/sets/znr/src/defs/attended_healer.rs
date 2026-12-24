use crate::helpers::*;
use crate::ids::ATTENDED_HEALER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Attended Healer: Whenever you gain life for the first time each turn, create a 1/1 white Cat creature token.
// {2}{W}: Another target Cleric gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENDED_HEALER,
        "Attended Healer",
        "{3}{W}",
        &["Kor", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, true),
            vec![],
            Effect::create_tokens(token("znr", token_ids::CAT_1_1_WHITE), 1),
        )
        .with_text("Whenever you gain life for the first time each turn, create a 1/1 white Cat creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Cleric").other())],
            Effect::gain_keyword(Objects::Target(0), Lifelink),
        )
        .with_text("{2}{W}: Another target Cleric gains lifelink until end of turn."),
    )
}
