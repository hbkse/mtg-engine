use crate::ids::OVERWHELMING_FORCES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Overwhelming Forces: Destroy all creatures target opponent controls. Draw a card for each creature destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERWHELMING_FORCES, "Overwhelming Forces", "{6}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            ))
            .named("destroyed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("destroyed"),
            },
        ]),
    )
}
