use crate::helpers::*;
use crate::ids::SINGULARITY_RUPTURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Singularity Rupture: Destroy all creatures, then any number of target players each mill half their library, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINGULARITY_RUPTURE, "Singularity Rupture", "{3}{U}{B}{B}").spell(
        vec![TargetSpec::player().any_number()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            Effect::ForEachPlayer {
                players: PlayerRef::EachTargetPlayer,
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Half {
                        of: Box::new(count(
                            ObjectFilter::in_zone(FilterZone::Library)
                                .owned_by(ControllerFilter::ThatPlayer),
                        )),
                        round_up: false,
                    },
                }),
            },
        ]),
    )
}
