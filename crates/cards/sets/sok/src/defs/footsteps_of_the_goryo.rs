use crate::helpers::*;
use crate::ids::FOOTSTEPS_OF_THE_GORYO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Footsteps of the Goryo: Return target creature card from your graveyard to the battlefield. Sacrifice that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOOTSTEPS_OF_THE_GORYO, "Footsteps of the Goryo", "{2}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("returned"),
                at_next_end_step(Effect::sacrifice(Objects::named("returned"))),
            ]),
        )
}
