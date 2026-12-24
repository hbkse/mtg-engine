use crate::helpers::*;
use crate::ids::SUMMON_FENRIR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Summon: Fenrir: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Crescent Fang — Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// II — Heavenward Howl — When you next cast a creature spell this turn, that creature enters with an additional +1/+1 counter on it.
// III — Ecliptic Growl — Draw a card if you control the creature with the greatest power or tied for the greatest power.
pub fn card() -> CardDefinition {
    // "The creature with the greatest power" is over all creatures, not
    // just yours: you control one tied for it when your greatest power is
    // at least everyone's.
    let greatest = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::saga(SUMMON_FENRIR, "Summon: Fenrir", "{2}{G}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Wolf"])
        .with_pt(3, 2)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("I — Crescent Fang — Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::delayed(
                    DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
                    Effect::gain_ability(
                        Objects::Triggering,
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                            condition: None,
                        }),
                    ),
                )
                .this_turn(),
            )
            .with_text("II — Heavenward Howl — When you next cast a creature spell this turn, that creature enters with an additional +1/+1 counter on it."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                // You control a creature (with none, "your greatest power"
                // would read 0 and tie with 0-power creatures).
                Effect::when(
                    Condition::All(vec![
                        you_control_one(ObjectFilter::creature().you_control()),
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(greatest(ObjectFilter::creature().you_control())),
                                Box::new(greatest(ObjectFilter::creature())),
                            ),
                            n: 0,
                        },
                    ]),
                    Effect::draw(1),
                ),
            )
            .with_text("III — Ecliptic Growl — Draw a card if you control the creature with the greatest power or tied for the greatest power."),
        )
}
