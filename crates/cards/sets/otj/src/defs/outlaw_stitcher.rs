use crate::helpers::*;
use crate::ids::OUTLAW_STITCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Outlaw Stitcher: When this creature enters, create a 2/2 blue and black Zombie Rogue creature token, then put two +1/+1 counters on that token for each spell you've cast this turn other than the first.
// Plot {4}{U} (You may pay {4}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    let spells_cast = || Amount::CountEvents {
        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
        window: Window::ThisTurn,
    };
    CardDefinition::creature(
        OUTLAW_STITCHER,
        "Outlaw Stitcher",
        "{3}{U}",
        &["Human", "Warlock"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("otj", token_ids::ZOMBIE_ROGUE), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    // No spell cast this turn (the Stitcher was put onto the
                    // battlefield, not cast) is no counters, not negative ones.
                    count: Amount::IfElse {
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: spells_cast(),
                            n: 1,
                        }),
                        then: Box::new(Amount::Scaled(
                            Box::new(Amount::Plus(Box::new(spells_cast()), -1)),
                            2,
                        )),
                        otherwise: Box::new(Amount::Fixed(0)),
                    },
                },
            ]),
        )
        .with_text("When this creature enters, create a 2/2 blue and black Zombie Rogue creature token, then put two +1/+1 counters on that token for each spell you've cast this turn other than the first."),
    )
    .with_ability(Ability::plot("{4}{U}"))
}
