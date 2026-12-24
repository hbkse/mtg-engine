use crate::helpers::*;
use crate::ids::KUKEMSSA_SERPENT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kukemssa Serpent: This creature can't attack unless defending player controls an Island.
// {U}, Sacrifice an Island: Target land an opponent controls becomes an Island until end of turn.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUKEMSSA_SERPENT,
        "Kukemssa Serpent",
        "{3}{U}",
        &["Serpent"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island").you_control()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(strings(&["Island"])),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{U}, Sacrifice an Island: Target land an opponent controls becomes an Island until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(control_at_least(
                ObjectFilter::permanent().subtype("Island").you_control(),
                1,
            )))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no Islands, sacrifice this creature."),
    )
}
