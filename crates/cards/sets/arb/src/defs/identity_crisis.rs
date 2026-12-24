use crate::ids::IDENTITY_CRISIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Identity Crisis: Exile all cards from target player's hand and graveyard.
pub fn card() -> CardDefinition {
    let theirs = |filter: ObjectFilter| filter.owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(IDENTITY_CRISIS, "Identity Crisis", "{2}{W}{W}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(theirs(ObjectFilter::card_in_hand()))),
            Effect::exile(Objects::Matching(theirs(ObjectFilter::card_in_graveyard()))),
        ]),
    )
}
