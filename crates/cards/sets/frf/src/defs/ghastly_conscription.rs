use crate::ids::GHASTLY_CONSCRIPTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ghastly Conscription: Exile all creature cards from target player's graveyard in a face-down pile, shuffle that pile, then manifest those cards. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHASTLY_CONSCRIPTION, "Ghastly Conscription", "{5}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::TargetPlayer(0)),
            ))
            .named("exiled"),
            // Rule 406.3: a face-down pile, shuffled.
            Effect::ShufflePile(Objects::named("exiled")).named("put away"),
            Effect::manifest(Objects::named("put away")),
        ]),
    )
}
