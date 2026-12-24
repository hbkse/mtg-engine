use crate::ids::ACADEMIC_DISPUTE;
use mtg_engine_core::ability::{Keyword::Reach, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Academic Dispute: Target creature blocks this turn if able. You may have it gain reach until end of turn.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACADEMIC_DISPUTE, "Academic Dispute", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 509.1c: a requirement for this turn's declaration.
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
            Effect::Optional {
                effect: Box::new(Effect::gain_keyword(Objects::Target(0), Reach)),
            },
            Effect::learn(),
        ]),
    )
}
