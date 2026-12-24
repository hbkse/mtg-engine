use crate::helpers::*;
use crate::ids::CAREFUL_CONSIDERATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Careful Consideration: Target player draws four cards, then discards three cards. If you cast this spell during your main phase, instead that player draws four cards, then discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAREFUL_CONSIDERATION, "Careful Consideration", "{2}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
            // Rule 601.2: judged as it was cast.
            Effect::if_else(
                Condition::WhenCast(Box::new(Condition::All(vec![
                    Condition::YourTurn,
                    Condition::Any(vec![
                        Condition::DuringStep(Step::PrecombatMain),
                        Condition::DuringStep(Step::PostcombatMain),
                    ]),
                ]))),
                discard_for(2, PlayerRef::Target(0)),
                discard_for(3, PlayerRef::Target(0)),
            ),
        ]),
    )
}
