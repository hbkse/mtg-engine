use crate::helpers::*;
use crate::ids::THE_UR_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// The Ur-Sphinx: Eminence — As long as The Ur-Sphinx is in the command zone or on the battlefield, other Sphinx spells you cast cost {1} less to cast.
// Flying
// Whenever one or more Sphinxes you control attack, each player mills that many cards. For each player, you may cast a card that player milled this way without paying its mana cost.
pub fn card() -> CardDefinition {
    let milled_by = |who| {
        Effect::cast_any_number(
            Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any)
                    .among(Objects::named("milled"))
                    .owned_by(who),
            ),
            true,
        )
        .cast_up_to(1)
    };
    let cast_yours = |yours| Condition::Matches {
        what: Objects::CastThisWay,
        filter: ObjectFilter::in_zone(FilterZone::Any).owned_by(yours),
    };
    CardDefinition::creature(
        THE_UR_SPHINX,
        "The Ur-Sphinx",
        "{6}{W}{U}{B}",
        &["Sphinx", "Avatar"],
        10,
        10,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::this_in_command_zone_or_on_battlefield(),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Sphinx").other(),
            amount: 1,
            per: None,
        },
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::permanent().subtype("Sphinx").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::EachPlayer,
                    count: Amount::EventAmount,
                }
                .named("milled"),
                // Rule 608.2g: at most one from each player's cards, cast
                // in the order you like: any of them first, then one the
                // other player milled.
                milled_by(ControllerFilter::Any),
                Effect::if_else(
                    cast_yours(ControllerFilter::You),
                    milled_by(ControllerFilter::Opponent),
                    Effect::when(
                        cast_yours(ControllerFilter::Opponent),
                        milled_by(ControllerFilter::You),
                    ),
                ),
            ]),
        )
        .with_text("Whenever one or more Sphinxes you control attack, each player mills that many cards. For each player, you may cast a card that player milled this way without paying its mana cost."),
    )
}
