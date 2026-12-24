use crate::helpers::*;
use crate::ids::RELEASE_TO_THE_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Release to the Wind: Exile target nonland permanent. For as long as that card remains exiled, its owner may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RELEASE_TO_THE_WIND, "Release to the Wind", "{2}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: true,
                cast_only: true,
                terms: PlayTerms {
                    player: Some(PlayerRef::OwnerOfTarget(0)),
                    ..Default::default()
                },
            },
        ]),
    )
}
