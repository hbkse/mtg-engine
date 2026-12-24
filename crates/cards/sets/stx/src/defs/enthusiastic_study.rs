use crate::ids::ENTHUSIASTIC_STUDY;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enthusiastic Study: Target creature gets +3/+1 and gains trample until end of turn.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENTHUSIASTIC_STUDY, "Enthusiastic Study", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 1),
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::learn(),
        ]),
    )
}
