use crate::ids::SIEGE_OF_TOWERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Siege of Towers: Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Target Mountain becomes a 3/1 creature. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIEGE_OF_TOWERS, "Siege of Towers", "{1}{R}")
        .with_ability(Ability::replicate("{1}{R}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Mountain"),
            )],
            // No duration: it stays a creature (rule 611.2a).
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((3, 1)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
}
