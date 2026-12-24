use crate::helpers::*;
use crate::ids::FIRE_BELLY_CHANGELING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Fire-Belly Changeling: Changeling (This card is every creature type.)
// {R}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
pub fn card() -> CardDefinition {
    let Ability::Activated(mut pump) =
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
    else {
        unreachable!()
    };
    // Rule 602.5b: this ability's own activations this turn.
    pump.condition = Some(Condition::Not(Box::new(Condition::AmountAtLeast {
        amount: Amount::CountEvents {
            event: EventFilter::new(EventKind::AbilityActivated).with(EventPredicate::ThisAbility),
            window: Window::ThisTurn,
        },
        n: 2,
    })));
    CardDefinition::creature(
        FIRE_BELLY_CHANGELING,
        "Fire-Belly Changeling",
        "{1}{R}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(Ability::Activated(pump).with_text(
        "{R}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.",
    ))
}
