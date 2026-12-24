use crate::helpers::*;
use crate::ids::SCALE_THE_HEIGHTS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scale the Heights: Put a +1/+1 counter on up to one target creature. You gain 2 life. You may play an additional land this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCALE_THE_HEIGHTS, "Scale the Heights", "{2}{G}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            plus_one_counter_on(Objects::Target(0)),
            Effect::gain_life(2),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
            Effect::draw(1),
        ]),
    )
}
