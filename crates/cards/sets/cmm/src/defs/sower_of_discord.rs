use crate::helpers::*;
use crate::ids::SOWER_OF_DISCORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sower of Discord: Flying
// As this creature enters, choose two players.
// Whenever damage is dealt to one of the chosen players, the other chosen player also loses that much life.
pub fn card() -> CardDefinition {
    // Rule 607.2d: with two players the two chosen are both of them, so
    // there's nothing to choose. The permanent records the opponent as the
    // chosen player; without a choice (it became a copy of this after it
    // entered) nobody was chosen, and nothing triggers.
    CardDefinition::creature(SOWER_OF_DISCORD, "Sower of Discord", "{4}{B}{B}", &["Demon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(
            Ability::triggered_if(
                Trigger::player_dealt_damage(Who::Any, None),
                Condition::SamePlayer(PlayerRef::ChosenPlayer, PlayerRef::ChosenPlayer),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOtherThanTriggering,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever damage is dealt to one of the chosen players, the other chosen player also loses that much life."),
        )
}
