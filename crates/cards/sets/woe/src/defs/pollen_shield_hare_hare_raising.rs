use crate::helpers::*;
use crate::ids::POLLEN_SHIELD_HARE_HARE_RAISING;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pollen-Shield Hare: Creature tokens you control get +1/+1.
// // Hare Raising: Target creature you control gains vigilance and gets +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLLEN_SHIELD_HARE_HARE_RAISING,
        "Pollen-Shield Hare",
        "{1}{W}",
        &["Rabbit"],
        2,
        2,
    )
    .with_ability(Ability::anthem(creatures_you_control().token(true), 1, 1))
    .with_adventure(
        CardDefinition::sorcery(POLLEN_SHIELD_HARE_HARE_RAISING, "Hare Raising", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Vigilance),
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: count(creatures_you_control()),
                        toughness: count(creatures_you_control()),
                    },
                ]),
            ),
    )
}
