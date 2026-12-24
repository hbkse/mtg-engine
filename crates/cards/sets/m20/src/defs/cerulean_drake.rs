use crate::ids::CERULEAN_DRAKE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Cerulean Drake: Flying
// Protection from red (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything red.)
// Sacrifice this creature: Counter target spell that targets you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CERULEAN_DRAKE, "Cerulean Drake", "{1}{U}", &["Drake"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::spell().targeting_player(ControllerFilter::You),
                )],
                Effect::counter(0),
            )
            .with_text("Sacrifice this creature: Counter target spell that targets you."),
        )
}
