use crate::helpers::*;
use crate::ids::FETID_GARGANTUA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Fetid Gargantua: {2}{B}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Whenever one or more +1/+1 counters are put on this creature, you may draw two cards. If you do, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FETID_GARGANTUA, "Fetid Gargantua", "{4}{B}", &["Horror"], 4, 4)
        .with_ability(
            Ability::activated(vec![mana("{2}{B}")], vec![], Effect::adapt(2))
                .with_text("{2}{B}: Adapt 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::draw(2),
                        lose(2, PlayerRef::Controller),
                    ])),
                },
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, you may draw two cards. If you do, you lose 2 life."),
        )
}
