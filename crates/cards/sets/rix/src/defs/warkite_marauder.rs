use crate::ids::WARKITE_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Warkite Marauder: Flying
// Whenever this creature attacks, target creature defending player controls loses all abilities and has base power and toughness 0/1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARKITE_MARAUDER,
        "Warkite Marauder",
        "{1}{U}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_base_pt: Some((0, 1)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("Whenever this creature attacks, target creature defending player controls loses all abilities and has base power and toughness 0/1 until end of turn."),
    )
}
