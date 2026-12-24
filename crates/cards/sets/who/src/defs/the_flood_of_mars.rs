use crate::helpers::{named, put_counters, strings};
use crate::ids::THE_FLOOD_OF_MARS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// The Flood of Mars: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// Water Always Wins — Whenever this creature attacks, put a flood counter on another target creature or land. If it's a creature, it becomes a copy of this creature. If it's a land, it becomes an Island in addition to its other types.
pub fn card() -> CardDefinition {
    let is = |card_type| Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::permanent().with(Predicate::Type(vec![card_type])),
    };
    CardDefinition::creature(THE_FLOOD_OF_MARS, "The Flood of Mars", "{2}{U}{U}", &["Alien", "Zombie", "Horror"], 3, 3)
        .with_keywords(&[Keyword::Islandwalk])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with(Predicate::Type(vec![CardType::Creature, CardType::Land]))
                        .other(),
                )],
                // Rule 608.2c: whether it's a land is asked once it has become
                // a copy (ruling). No duration: 611.2a.
                Effect::seq(vec![
                    put_counters(Objects::Target(0), named("flood"), 1),
                    Effect::when(
                        is(CardType::Creature),
                        Effect::BecomeCopy {
                            what: Objects::Target(0),
                            of: Objects::This,
                            except: Default::default(),
                            keep_this_ability: false,
                            until_end_of_turn: false,
                        },
                    ),
                    Effect::when(
                        is(CardType::Land),
                        Effect::Continuous {
                            what: Objects::Target(0),
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_subtypes: strings(&["Island"]),
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ),
                ]),
            )
            .with_text("Water Always Wins — Whenever this creature attacks, put a flood counter on another target creature or land. If it's a creature, it becomes a copy of this creature. If it's a land, it becomes an Island in addition to its other types."),
        )
}
