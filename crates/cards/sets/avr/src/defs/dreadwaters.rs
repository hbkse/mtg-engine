use crate::ids::DREADWATERS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreadwaters: Target player mills X cards, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREADWATERS, "Dreadwaters", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::Count,
            },
        },
    )
}
