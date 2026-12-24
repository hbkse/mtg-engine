use crate::helpers::*;
use crate::ids::ROOTHA_MASTERING_THE_MOMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::EventRole;
use mtg_engine_core::turn::Step;

// Rootha, Mastering the Moment: At the beginning of combat on your turn, if you've cast an instant or sorcery spell this turn, create an X/X blue and red Elemental creature token with flying and haste, where X is the greatest mana value among instant and sorcery spells you've cast this turn.
pub fn card() -> CardDefinition {
    let spells = || EventFilter::cast(Who::You, instant_or_sorcery_spell());
    let its_mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    let greatest = || Amount::named("greatest");
    CardDefinition::creature(
        ROOTHA_MASTERING_THE_MOMENT,
        "Rootha, Mastering the Moment",
        "{2}{U}{R}",
        &["Orc", "Sorcerer"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(spells()),
            vec![],
            Effect::seq(vec![
                // Rules 608.2h / 202.3e: each spell as it was on the stack,
                // with the value chosen for X.
                Effect::call_amount("greatest", Amount::Fixed(0)),
                Effect::ForEachObject {
                    what: Objects::InEvents {
                        event: Box::new(spells()),
                        window: Window::ThisTurn,
                        role: EventRole::Object,
                    },
                    effect: Box::new(Effect::call_amount(
                        "greatest",
                        Amount::IfElse {
                            condition: Box::new(Condition::AmountAtLeast {
                                amount: Amount::Minus(
                                    Box::new(its_mana_value()),
                                    Box::new(greatest()),
                                ),
                                n: 1,
                            }),
                            then: Box::new(its_mana_value()),
                            otherwise: Box::new(greatest()),
                        },
                    )),
                },
                Effect::sized_tokens(
                    token("soc", token_ids::ELEMENTAL_X_X_BLUE_RED),
                    Amount::Fixed(1),
                    greatest(),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you've cast an instant or sorcery spell this turn, create an X/X blue and red Elemental creature token with flying and haste, where X is the greatest mana value among instant and sorcery spells you've cast this turn."),
    )
}
