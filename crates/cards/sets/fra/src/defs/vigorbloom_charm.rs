use crate::helpers::*;
use crate::ids::VIGORBLOOM_CHARM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Vigorbloom Charm: Choose one — • Target permanent you control gains hexproof and indestructible until end of turn. • You draw a card and gain 3 life. • Put a +1/+1 counter on target creature you control. Then it fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIGORBLOOM_CHARM, "Vigorbloom Charm", "{G}{W}").modal(vec![
        (
            vec![TargetSpec::permanent().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Hexproof),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::gain_life(3)]),
        ),
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        ),
    ])
}
