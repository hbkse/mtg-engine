use crate::helpers::*;
use crate::ids::SCARWOOD_HAG;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Scarwood Hag: {G}{G}{G}{G}, {T}: Target creature gains forestwalk until end of turn.
// {T}: Target creature loses forestwalk until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCARWOOD_HAG, "Scarwood Hag", "{1}{G}", &["Hag"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{G}{G}{G}{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Forestwalk),
            )
            .with_text("{G}{G}{G}{G}, {T}: Target creature gains forestwalk until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Forestwalk],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{T}: Target creature loses forestwalk until end of turn."),
        )
}
