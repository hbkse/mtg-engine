use crate::helpers::*;
use crate::ids::DRAGON_CULTIST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Dragon Cultist: Commander creatures you own have "At the beginning of your end step, if a source you controlled dealt 5 or more damage this turn, create a 4/4 red Dragon creature token with flying."
pub fn card() -> CardDefinition {
    background(DRAGON_CULTIST, "Dragon Cultist", "{4}{R}").with_ability(commander_creatures_have(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                // One source's total, dealt at once or not, by who
                // controlled it then (rulings).
                amount: Amount::GreatestSumOfOne {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .with(EventPredicate::SourceControlledThen(Who::You)),
                    window: Window::ThisTurn,
                    role: EventRole::Source,
                },
                n: 5,
            },
            vec![],
            Effect::create_tokens(token("clb", token_ids::DRAGON_4_4_RED_FLYING), 1),
        )
        .with_text("At the beginning of your end step, if a source you controlled dealt 5 or more damage this turn, create a 4/4 red Dragon creature token with flying."),
    ))
}
