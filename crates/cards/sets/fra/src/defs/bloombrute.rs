use crate::helpers::*;
use crate::ids::BLOOMBRUTE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bloombrute: Whenever you gain life, draw a card. This ability triggers only once each turn. {4}{G}{W}: Target creature gains trample and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOMBRUTE,
        "Bloombrute",
        "{2}{G}{W}",
        &["Plant", "Elemental"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever you gain life, draw a card. This ability triggers only once each turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{W}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        )
        .with_text("{4}{G}{W}: Target creature gains trample and lifelink until end of turn."),
    )
}
