use crate::helpers::*;
use crate::ids::GRINDING_STATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Grinding Station: {T}, Sacrifice an artifact: Target player mills three cards.
// Whenever an artifact enters, you may untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRINDING_STATION, "Grinding Station", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeMatching(artifact())],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: 3.into(),
                },
            )
            .with_text("{T}, Sacrifice an artifact: Target player mills three cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(artifact()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::This)),
                },
            )
            .with_text("Whenever an artifact enters, you may untap this artifact."),
        )
}
