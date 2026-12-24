use crate::helpers::*;
use crate::ids::TEYSA_KARLOV;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;
// Teysa Karlov: If a creature dying causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// Creature tokens you control have vigilance and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYSA_KARLOV,
        "Teysa Karlov",
        "{2}{W}{B}",
        &["Human", "Advisor"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::dies(ObjectFilter::creature()),
        ),
    ))
    .with_ability(Ability::grant(
        creatures_you_control().token(true),
        Keyword::Vigilance,
    ))
    .with_ability(Ability::grant(
        creatures_you_control().token(true),
        Keyword::Lifelink,
    ))
}
