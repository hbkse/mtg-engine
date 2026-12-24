use crate::ids::LANTERN_OF_INSIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::TargetSpec;

// Lantern of Insight: Players play with the top card of their libraries revealed.
// {T}, Sacrifice this artifact: Target player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LANTERN_OF_INSIGHT, "Lantern of Insight", "{1}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::PlayWithTopCardRevealed),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::Shuffle {
                    player: PlayerRef::Target(0),
                },
            )
            .with_text("{T}, Sacrifice this artifact: Target player shuffles."),
        )
}
