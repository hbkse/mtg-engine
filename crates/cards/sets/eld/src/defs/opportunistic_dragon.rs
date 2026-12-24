use crate::ids::OPPORTUNISTIC_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Opportunistic Dragon: Flying
// When this creature enters, choose target Human or artifact an opponent controls. For as long as this creature remains on the battlefield, gain control of that permanent, it loses all abilities, and it can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPPORTUNISTIC_DRAGON,
        "Opportunistic Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().opponent_controls().any_of(vec![
                    ObjectFilter::permanent().subtype("Human"),
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                ]),
            )],
            // Rule 611.2b: as long as the Dragon remains on the battlefield.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                ])),
            },
        )
        .with_text("When this creature enters, choose target Human or artifact an opponent controls. For as long as this creature remains on the battlefield, gain control of that permanent, it loses all abilities, and it can't attack or block."),
    )
}
