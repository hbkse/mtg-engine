use crate::helpers::*;
use crate::ids::ZEGANA_UTOPIAN_SPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
// Zegana, Utopian Speaker: When Zegana enters, if you control another creature with a +1/+1 counter on it, draw a card.
// {4}{G}{U}: Adapt 4. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
// Each creature you control with a +1/+1 counter on it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEGANA_UTOPIAN_SPEAKER,
        "Zegana, Utopian Speaker",
        "{2}{G}{U}",
        &["Merfolk", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                creatures_you_control()
                    .other()
                    .with_counter(CounterKind::PlusOnePlusOne),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When Zegana enters, if you control another creature with a +1/+1 counter on it, draw a card."),
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{G}{U}")], vec![], Effect::adapt(4))
            .with_text("{4}{G}{U}: Adapt 4."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        ability: Box::new(Ability::Keyword(Keyword::Trample)),
    }))
}
