use crate::helpers::*;
use crate::ids::BOOM_SCHOLAR;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Boom Scholar: Exhaust abilities of other permanents you control cost {2} less to activate.
// Exhaust — {4}{R}{G}: Creatures and Vehicles you control gain trample until end of turn. Put two +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOOM_SCHOLAR,
        "Boom Scholar",
        "{1}{R}{G}",
        &["Goblin", "Advisor"],
        3,
        3,
    )
    // Rules 702.177a / 118.7a.
    .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::Exhaust,
        filter: ObjectFilter::permanent().you_control().other(),
        amount: 2,
        for_each: None,
    }))
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{4}{R}{G}"))],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creature_or_vehicle().you_control()),
                    Keyword::Trample,
                ),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: 2.into(),
                },
            ]),
            false,
        )
        .with_text("Exhaust — {4}{R}{G}: Creatures and Vehicles you control gain trample until end of turn. Put two +1/+1 counters on this creature."),
    )
}
