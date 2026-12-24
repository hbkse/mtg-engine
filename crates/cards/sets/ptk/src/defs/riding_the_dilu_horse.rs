use crate::helpers::*;
use crate::ids::RIDING_THE_DILU_HORSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Riding the Dilu Horse: Target creature gets +2/+2 and gains horsemanship. (It can't be blocked except by creatures with horsemanship. This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIDING_THE_DILU_HORSE, "Riding the Dilu Horse", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 611.2a: no duration.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::ModifyPowerToughness {
                    power: 2,
                    toughness: 2,
                },
                until_end_of_turn: false,
            },
            gains_keyword_indefinitely(Objects::Target(0), Keyword::Horsemanship),
        ]),
    )
}
