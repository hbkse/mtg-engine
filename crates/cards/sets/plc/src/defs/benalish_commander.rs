use crate::helpers::*;
use crate::ids::BENALISH_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Benalish Commander: Benalish Commander's power and toughness are each equal to the number of Soldiers you control.
// Suspend X—{X}{W}{W}. X can't be 0.
// Whenever a time counter is removed from this card while it's exiled, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    let soldiers = || count(ObjectFilter::permanent().you_control().subtype("Soldier"));
    CardDefinition::creature(
        BENALISH_COMMANDER,
        "Benalish Commander",
        "{3}{W}",
        &["Human", "Soldier"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: soldiers(),
            toughness: soldiers(),
        },
    ))
    .suspend_x("{X}{W}{W}")
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
            None,
            vec![],
            Effect::create_tokens(token("plc", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever a time counter is removed from this card while it's exiled, create a 1/1 white Soldier creature token."),
    )
}
