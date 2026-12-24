use crate::helpers::*;
use crate::ids::RIVETEERS_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Riveteers Charm: Choose one —
// • Target opponent sacrifices a creature or planeswalker they control with the greatest mana value among creatures and planeswalkers they control.
// • Exile the top three cards of your library. Until your next end step, you may play those cards.
// • Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIVETEERS_CHARM, "Riveteers Charm", "{B}{R}{G}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            // Rule 202.3: ties are the opponent's to break (701.21a).
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: creature_or_planeswalker().with(Predicate::GreatestManaValueAmong(
                    Box::new(creature_or_planeswalker()),
                )),
                count: Amount::Fixed(1),
            },
        ),
        (vec![], may_play_top(3, None, PlayUntil::YourNextEndStep)),
        (
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        ),
    ])
}
