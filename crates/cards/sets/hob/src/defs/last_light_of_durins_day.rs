use crate::helpers::*;
use crate::ids::LAST_LIGHT_OF_DURINS_DAY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Last Light of Durin's Day: Whenever a Mountain you control enters, put a quest counter on this enchantment. If it has six or more quest counters on it, sacrifice it. If you do, search your hand and/or library for a Dragon card and put it onto the battlefield. If you search your library this way, shuffle.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    let quest = named("quest");
    CardDefinition::enchantment(
        LAST_LIGHT_OF_DURINS_DAY,
        "Last Light of Durin's Day",
        "{1}{R}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Mountain").you_control()),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, quest.clone(), 1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(quest),
                        },
                        n: 6,
                    },
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::when(
                            Condition::YouSacrificedThisWay,
                            // Rule 701.23a: only a library searched is shuffled.
                            Effect::search_and_or(
                                vec![
                                    CardSource::HandOf(PlayerRef::Controller),
                                    CardSource::Library,
                                ],
                                |from| Effect::ChooseCards {
                                    chooser: PlayerRef::Controller,
                                    from,
                                    filter: ObjectFilter::in_zone(FilterZone::Any)
                                        .subtype("Dragon"),
                                    min: 0,
                                    max: 1,
                                    destination: CardDestination::Battlefield,
                                    rest: RestDestination::ShuffleLibrary,
                                    together: vec![],
                                },
                            ),
                        ),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever a Mountain you control enters, put a quest counter on this enchantment. If it has six or more quest counters on it, sacrifice it. If you do, search your hand and/or library for a Dragon card and put it onto the battlefield. If you search your library this way, shuffle."),
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
