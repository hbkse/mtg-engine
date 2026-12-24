use crate::ids::WHACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Whack: This spell costs {3} less to cast if it targets a white creature.
// Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHACK, "Whack", "{3}{B}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
            }),
        })
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -4, -4))
}
