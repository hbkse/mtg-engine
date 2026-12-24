use crate::ids::DREADFUL_AS_THE_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Dreadful as the Storm: Target creature has base power and toughness 5/5 until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREADFUL_AS_THE_STORM, "Dreadful as the Storm", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                }),
            ),
            Effect::ring_tempts_you(),
        ]),
    )
}
