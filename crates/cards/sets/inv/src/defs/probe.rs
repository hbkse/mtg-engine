use crate::helpers::*;
use crate::ids::PROBE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Probe: Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
// Draw three cards, then discard two cards. If this spell was kicked, target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROBE, "Probe", "{2}{U}")
        .with_ability(Ability::kicker("{1}{B}"))
        .spell(
            vec![TargetSpec::player().if_kicked()],
            Effect::seq(vec![
                Effect::draw(3),
                discard(2),
                Effect::when(Condition::Kicked, discard_for(2, PlayerRef::Target(0))),
            ]),
        )
}
