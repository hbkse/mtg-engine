use crate::helpers::*;
use crate::ids::DYNAHEIR_INVOKER_ADEPT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;

// Dynaheir, Invoker Adept: Haste
// You may activate abilities of other creatures you control as though those creatures had haste.
// {T}: When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it, copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DYNAHEIR_INVOKER_ADEPT, "Dynaheir, Invoker Adept", "{1}{U}{R}{W}", &["Human", "Wizard"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::ActivateAsThoughHaste {
            filter: creatures_you_control().other(),
        }))
        .with_ability(
            // Rules 603.7b-c, 602.2b.
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::Delayed {
                    at: DelayedAt::NextTime(Box::new(Trigger::On(
                        EventFilter::new(EventKind::AbilityActivated)
                            .by(Who::You)
                            .with(EventPredicate::ManaSpentAtLeast(4)),
                    ))),
                    effect: Box::new(Effect::CopyAbility {
                        target: Objects::TriggeringOther,
                    }),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("{T}: When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it, copy that ability. You may choose new targets for the copy."),
        )
}
