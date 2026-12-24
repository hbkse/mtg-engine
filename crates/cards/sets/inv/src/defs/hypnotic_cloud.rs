use crate::helpers::*;
use crate::ids::HYPNOTIC_CLOUD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hypnotic Cloud: Kicker {4}
// Target player discards a card. If this spell was kicked, that player discards three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HYPNOTIC_CLOUD, "Hypnotic Cloud", "{1}{B}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::if_else(
                Condition::Kicked,
                discard_for(3, PlayerRef::Target(0)),
                discard_for(1, PlayerRef::Target(0)),
            ),
        )
}
