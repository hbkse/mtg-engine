use crate::helpers::*;
use crate::ids::FLOURISHING_GRAPPLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flourishing Grapple: Target creature or planeswalker an opponent controls that's red or white loses all abilities until end of turn. Target creature you control deals damage equal to its power to that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLOURISHING_GRAPPLE, "Flourishing Grapple", "{G}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Planeswalker)
                    .opponent_controls()
                    .color(Color::Red)
                    .color(Color::White),
            ),
            TargetSpec::creature().you_control(),
        ],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
            ),
            deals_its(1, 0, Quantity::Power),
        ]),
    )
}
