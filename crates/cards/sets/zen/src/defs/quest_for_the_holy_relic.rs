use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_HOLY_RELIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quest for the Holy Relic: Whenever you cast a creature spell, you may put a quest counter on this enchantment.
// Remove five quest counters from this enchantment and sacrifice it: Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_THE_HOLY_RELIC, "Quest for the Holy Relic", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever you cast a creature spell, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 5,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::seq(vec![
                    Effect::search_library(
                        ObjectFilter::card_in_library().subtype("Equipment"),
                        1,
                        CardDestination::Battlefield,
                    ).named("found"),
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1).named("chosen"),
                    Effect::Attach {
                        what: Objects::named("found"),
                        to: Objects::named("chosen"),
                    },
                ]),
            )
            .with_text("Remove five quest counters from this enchantment and sacrifice it: Search your library for an Equipment card, put it onto the battlefield, attach it to a creature you control, then shuffle."),
        )
}
