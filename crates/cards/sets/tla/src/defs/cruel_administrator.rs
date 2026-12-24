use crate::helpers::token;
use crate::ids::CRUEL_ADMINISTRATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cruel Administrator: Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
// Whenever this creature attacks, create a 2/2 red Soldier creature token with firebending 1. (Whenever it attacks, add {R}. This mana lasts until end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUEL_ADMINISTRATOR,
        "Cruel Administrator",
        "{3}{B}{R}",
        &["Human", "Soldier"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::you_attacked_this_turn()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(token("tla", token_ids::SOLDIER_2_2_RED_FIREBENDING_1), 1),
        )
        .with_text("Whenever this creature attacks, create a 2/2 red Soldier creature token with firebending 1."),
    )
}
