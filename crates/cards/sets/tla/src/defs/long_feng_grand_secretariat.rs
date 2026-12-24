use crate::helpers::*;
use crate::ids::LONG_FENG_GRAND_SECRETARIAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Long Feng, Grand Secretariat: Whenever another creature you control or a land you control is put into a graveyard from the battlefield, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONG_FENG_GRAND_SECRETARIAT,
        "Long Feng, Grand Secretariat",
        "{1}{B/G}{B/G}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.10a: judged as the permanent last existed on the battlefield.
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature().other(),
                    ObjectFilter::permanent().with_type(CardType::Land),
                ]),
                FilterZone::Battlefield,
            ),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            plus_counter(0),
        )
        .with_text("Whenever another creature you control or a land you control is put into a graveyard from the battlefield, put a +1/+1 counter on target creature you control."),
    )
}
