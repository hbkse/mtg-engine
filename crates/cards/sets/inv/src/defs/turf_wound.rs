use crate::ids::TURF_WOUND;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Turf Wound: Target player can't play lands this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURF_WOUND, "Turf Wound", "{2}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::cant_play_lands(Who::You),
            ),
            Effect::draw(1),
        ]),
    )
}
