use crate::ids::SUNRISE_CAVALIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Sunrise Cavalier: Trample, haste
// If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNRISE_CAVALIER, "Sunrise Cavalier", "{1}{R}{W}", &["Human", "Knight"], 3, 3)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
        .with_ability(Ability::triggered(
        Trigger::day_night_changes(),
        vec![TargetSpec::creature().you_control()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
    .with_text("Whenever day becomes night or night becomes day, put a +1/+1 counter on target creature you control."))
}
