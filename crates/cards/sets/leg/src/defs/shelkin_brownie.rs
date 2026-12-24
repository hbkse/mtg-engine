use crate::ids::SHELKIN_BROWNIE;
use mtg_engine_core::ability::{Ability, Cost, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Shelkin Brownie: {T}: Target creature loses all "bands with other" abilities until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHELKIN_BROWNIE,
        "Shelkin Brownie",
        "{1}{G}",
        &["Ouphe"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keyword_abilities: vec![KeywordAbility::BandsWithOther],
                    ..Default::default()
                }),
            ),
        )
        .with_text(
            "{T}: Target creature loses all \"bands with other\" abilities until end of turn.",
        ),
    )
}
