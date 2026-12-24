use crate::helpers::*;
use crate::ids::MIST_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Mist Dragon: {0}: This creature gains flying. (This effect lasts indefinitely.)
// {0}: This creature loses flying. (This effect lasts indefinitely.)
// {3}{U}{U}: This creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIST_DRAGON, "Mist Dragon", "{4}{U}{U}", &["Dragon"], 4, 4)
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                gains_keyword_indefinitely(Objects::This, Keyword::Flying),
            )
            .with_text("{0}: This creature gains flying."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{0}")],
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("{0}: This creature loses flying."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}{U}")],
                vec![],
                Effect::phase_out(Objects::This),
            )
            .with_text("{3}{U}{U}: This creature phases out."),
        )
}
