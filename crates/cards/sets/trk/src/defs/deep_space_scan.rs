use crate::ids::DEEP_SPACE_SCAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Deep Space Scan: Strange new worlds — Draw X cards, where X is the number of differently named lands you control. You have no maximum hand size until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEEP_SPACE_SCAN, "Deep Space Scan", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::DistinctNames,
                },
            },
            Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::NoMaximumHandSize),
            ]))),
        ]),
    )
}
