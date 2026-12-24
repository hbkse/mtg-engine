use crate::helpers::*;
use crate::ids::AETHERIC_AMPLIFIER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aetheric Amplifier: {T}: Add one mana of any color.
// {4}, {T}: Choose one. Activate only as a sorcery.
// • Double the number of each kind of counter on target permanent.
// • Double the number of each kind of counter you have.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHERIC_AMPLIFIER, "Aetheric Amplifier", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                modes: vec![
                    SpellMode::new(
                        vec![TargetSpec::object(ObjectFilter::permanent())],
                        Effect::DoubleCounters {
                            on: Objects::Target(0),
                            counter: None,
                        },
                    ),
                    SpellMode::new(
                        vec![],
                        Effect::DoublePlayerCounters {
                            player: PlayerRef::Controller,
                            counter: None,
                        },
                    ),
                ],
                ..ActivatedAbility::new(vec![mana("{4}"), Cost::Tap], vec![], Effect::seq(vec![]))
            })
            .with_text("{4}, {T}: Choose one. Activate only as a sorcery."),
        )
}
