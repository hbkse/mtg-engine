use crate::ids::ENTER_THE_UNKNOWN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enter the Unknown: Target creature you control explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back or put it into your graveyard.)
// You may play an additional land this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTER_THE_UNKNOWN, "Enter the Unknown", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::explores(Objects::Target(0)),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        ]),
    )
}
