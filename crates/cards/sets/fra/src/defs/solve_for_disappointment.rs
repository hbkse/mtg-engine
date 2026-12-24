use crate::ids::SOLVE_FOR_DISAPPOINTMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Solve for Disappointment: Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card. Empower Jace 1. (Put a loyalty counter on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SOLVE_FOR_DISAPPOINTMENT,
        "Solve for Disappointment",
        "{1}{B}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rules 701.20a, 701.9a: revealed, then discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::empower_jace(1),
        ]),
    )
}
