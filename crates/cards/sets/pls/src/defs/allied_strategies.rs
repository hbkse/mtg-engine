use crate::ids::ALLIED_STRATEGIES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Allied Strategies: Domain — Target player draws a card for each basic land type among lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALLIED_STRATEGIES, "Allied Strategies", "{4}{U}").spell(
        vec![TargetSpec::player()],
        Effect::DrawCards {
            player: PlayerRef::Target(0),
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_target(0),
                ),
                what: Aggregate::BasicLandTypes,
            },
        },
    )
}
