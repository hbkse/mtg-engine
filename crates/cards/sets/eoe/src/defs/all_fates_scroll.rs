use crate::helpers::*;
use crate::ids::ALL_FATES_SCROLL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// All-Fates Scroll: {T}: Add one mana of any color.
// {7}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALL_FATES_SCROLL, "All-Fates Scroll", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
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
            )
            .with_text("{7}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of differently named lands you control."),
        )
}
