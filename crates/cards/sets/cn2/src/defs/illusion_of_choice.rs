use crate::ids::ILLUSION_OF_CHOICE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;

// Illusion of Choice: You choose how each player votes this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ILLUSION_OF_CHOICE, "Illusion of Choice", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::chooses_votes_of(ControllerFilter::Any),
            ),
            Effect::draw(1),
        ]),
    )
}
