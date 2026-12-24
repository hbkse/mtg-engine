use crate::helpers::*;
use crate::ids::URGE_TO_FEED;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Urge to Feed: Target creature gets -3/-3 until end of turn. You may tap any number of untapped Vampire creatures you control. If you do, put a +1/+1 counter on each of those Vampires.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URGE_TO_FEED, "Urge to Feed", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -3, -3),
            Effect::choose_any_number(
                PlayerRef::Controller,
                creatures_you_control().subtype("Vampire").tapped(false),
            )
            .named("chosen"),
            Effect::Tap(Objects::named("chosen")),
            Effect::PutCounters {
                on: Objects::named("chosen"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
