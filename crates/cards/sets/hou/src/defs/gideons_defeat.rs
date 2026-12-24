use crate::helpers::*;
use crate::ids::GIDEONS_DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Gideon's Defeat: Exile target white creature that's attacking or blocking. If it was a Gideon planeswalker, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIDEONS_DEFEAT, "Gideon's Defeat", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().color(Color::White).in_combat(),
        )],
        Effect::seq(vec![
            // Rule 608.2h: judged as it last existed on the battlefield.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: planeswalker().subtype("Gideon"),
                },
                Effect::gain_life(5),
            ),
            Effect::exile(Objects::Target(0)),
        ]),
    )
}
