use crate::ids::GALADRIELS_DISMISSAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galadriel's Dismissal: Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
// Target creature phases out. If this spell was kicked, each creature target player controls phases out instead. (Treat phased-out creatures and anything attached to them as though they don't exist until their controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALADRIELS_DISMISSAL, "Galadriel's Dismissal", "{W}")
        .with_ability(Ability::kicker("{2}{W}"))
        .spell(
            vec![
                TargetSpec::creature().unless_kicked(),
                TargetSpec::player().if_kicked(),
            ],
            Effect::if_else(
                Condition::Kicked,
                Effect::phase_out(Objects::Matching(
                    ObjectFilter::creature().controlled_by_target(0),
                )),
                Effect::phase_out(Objects::Target(0)),
            ),
        )
}
