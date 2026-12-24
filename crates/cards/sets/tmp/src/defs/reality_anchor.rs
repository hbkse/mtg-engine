use crate::ids::REALITY_ANCHOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Reality Anchor: Target creature loses shadow until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REALITY_ANCHOR, "Reality Anchor", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Shadow],
                    ..Default::default()
                }),
            ),
            Effect::draw(1),
        ]),
    )
}
