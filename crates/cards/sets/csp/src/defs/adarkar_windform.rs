use crate::helpers::*;
use crate::ids::ADARKAR_WINDFORM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Adarkar Windform: Flying
// {1}{S}: Target creature loses flying until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADARKAR_WINDFORM,
        "Adarkar Windform",
        "{4}{U}",
        &["Illusion"],
        3,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{S}")],
            vec![TargetSpec::creature()],
            // Rule 613.1f: an ability-removing effect.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}{S}: Target creature loses flying until end of turn."),
    )
}
