use crate::helpers::*;
use crate::ids::TREASURE_NABBER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Treasure Nabber: Whenever an opponent taps an artifact for mana, gain control of that artifact until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREASURE_NABBER, "Treasure Nabber", "{2}{R}", &["Goblin", "Rogue"], 3, 2).with_ability(
        Ability::triggered(
            // Rule 106.12a: whoever controls it is who taps it for mana.
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            ),
            vec![],
            Effect::UntilEndOfYourNextTurn(Box::new(Effect::GainControl {
                what: Objects::Triggering,
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            })),
        )
        .with_text("Whenever an opponent taps an artifact for mana, gain control of that artifact until the end of your next turn."),
    )
}
