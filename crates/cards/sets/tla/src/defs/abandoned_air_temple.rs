use crate::helpers::*;
use crate::ids::ABANDONED_AIR_TEMPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Abandoned Air Temple: This land enters tapped unless you control a basic land.
// {T}: Add {W}.
// {3}{W}, {T}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(ABANDONED_AIR_TEMPLE, "Abandoned Air Temple")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}"), Cost::Tap],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{3}{W}, {T}: Put a +1/+1 counter on each creature you control."),
        )
}
