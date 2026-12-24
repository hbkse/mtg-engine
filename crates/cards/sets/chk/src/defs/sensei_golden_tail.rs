use crate::helpers::*;
use crate::ids::SENSEI_GOLDEN_TAIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Sensei Golden-Tail: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and becomes a Samurai in addition to its other creature types. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let lasting = |kind| Effect::Continuous {
        what: Objects::Target(0),
        kind,
        // Rule 611.2a: no duration stated.
        until_end_of_turn: false,
    };
    CardDefinition::creature(SENSEI_GOLDEN_TAIL, "Sensei Golden-Tail", "{1}{W}", &["Fox", "Samurai"], 2,
1).legendary()
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::Named("training".into()),
                    count: Amount::Fixed(1),
                },
                lasting(ContinuousEffectKind::GainAbility(Box::new(Ability::bushido(1)))),
                lasting(ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: vec!["Samurai".into()],
                    ..Default::default()
                })),
            ]),
        )
        .activate_only_as_sorcery()
        .with_text("{1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and becomes a Samurai in addition to its other creature types. Activate only as a sorcery."),
    )
}
