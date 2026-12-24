use crate::helpers::*;
use crate::ids::EVOLUTION_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Evolution Charm: Choose one —
// • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// • Return target creature card from your graveyard to your hand.
// • Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVOLUTION_CHARM, "Evolution Charm", "{1}{G}").modal(vec![
        (vec![], search_basic_lands(1, CardDestination::Hand)),
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        ),
    ])
}
