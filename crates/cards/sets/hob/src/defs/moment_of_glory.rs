use crate::helpers::*;
use crate::ids::MOMENT_OF_GLORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moment of Glory: Put a +1/+1 counter on target creature you control. If this spell was cast from a graveyard, also put a +1/+1 counter on each other creature you control.
// Flashback {4}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOMENT_OF_GLORY, "Moment of Glory", "{W}")
        .with_ability(Ability::flashback("{4}{W}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::when(
                    Condition::CastFromGraveyard,
                    plus_one_counter_on(Objects::Matching(
                        creatures_you_control().other_than_target(0),
                    )),
                ),
            ]),
        )
}
