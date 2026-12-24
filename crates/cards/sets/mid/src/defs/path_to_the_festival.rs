use crate::helpers::*;
use crate::ids::PATH_TO_THE_FESTIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Path to the Festival: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Then if there are three or more basic land types among lands you control, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_TO_THE_FESTIVAL, "Path to the Festival", "{2}{G}")
        .with_ability(Ability::flashback("{4}{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                search_basic_lands(1, CardDestination::BattlefieldTapped),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent()
                                    .with_type(CardType::Land)
                                    .you_control(),
                            ),
                            what: Aggregate::BasicLandTypes,
                        },
                        n: 3,
                    },
                    Effect::scry(1),
                ),
            ]),
        )
}
