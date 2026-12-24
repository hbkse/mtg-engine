use crate::helpers::*;
use crate::ids::CHRONATOG_TOTEM;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Chronatog Totem: {T}: Add {U}.
// {1}{U}: This artifact becomes a 1/2 blue Atog artifact creature until end of turn.
// {0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn and only if this permanent is a creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHRONATOG_TOTEM, "Chronatog Totem", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        // Rule 205.1b: any other creature types are replaced.
                        set_subtypes: Some(vec!["Atog".to_string()]),
                        set_colors: Some(vec![Color::Blue]),
                        set_base_pt: Some((1, 2)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}{U}: This artifact becomes a 1/2 blue Atog artifact creature until end of turn."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                once_per_turn: true,
                condition: Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature(),
                }),
                ..ActivatedAbility::new(
                    vec![mana("{0}")],
                    vec![],
                    Effect::seq(vec![
                        Effect::pump_self(3, 3),
                        // Rules 614.10 / 614.10a.
                        Effect::SkipTurns {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(1),
                        },
                    ]),
                )
            })
            .with_text("{0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once each turn and only if this permanent is a creature."),
        )
}
