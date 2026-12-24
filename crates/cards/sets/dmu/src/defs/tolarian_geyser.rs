use crate::ids::TOLARIAN_GEYSER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tolarian Geyser: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// Return target creature to its owner's hand. Draw a card. If this spell was kicked, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOLARIAN_GEYSER, "Tolarian Geyser", "{2}{U}")
        .with_ability(Ability::kicker("{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
                Effect::when(Condition::Kicked, Effect::gain_life(3)),
            ]),
        )
}
