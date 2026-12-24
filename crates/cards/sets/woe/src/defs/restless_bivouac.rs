use crate::helpers::*;
use crate::ids::RESTLESS_BIVOUAC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Restless Bivouac: This land enters tapped.
// {T}: Add {R} or {W}.
// {1}{R}{W}: This land becomes a 2/2 red and white Ox creature until end of turn. It's still a land.
// Whenever this land attacks, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_BIVOUAC, "Restless Bivouac")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Red, ManaType::White]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{W}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Ox".into()],
                        set_colors: Some(vec![Color::Red, Color::White]),
                        set_base_pt: Some((2, 2)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{R}{W}: This land becomes a 2/2 red and white Ox creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creatures_you_control())],
                plus_counter(0),
            )
            .with_text("Whenever this land attacks, put a +1/+1 counter on target creature you control."),
        )
}
