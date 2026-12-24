use crate::ids::BARON_STRUCKER_HYDRA_OVERLORD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Baron Strucker, HYDRA Overlord: Villain spells you cast cost {1} less to cast.
// Whenever another Villain you control enters, you may have it connive. Do this only once each turn. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARON_STRUCKER_HYDRA_OVERLORD,
        "Baron Strucker, HYDRA Overlord",
        "{2}{B}",
        &["Human", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Villain"),
        amount: 1,
        per: None,
    }))
    .with_ability(
        // Rule 603.2h: once it has been done this turn, it doesn't trigger
        // again.
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::connive_objects(Objects::Triggering),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever another Villain you control enters, you may have it connive. Do this only once each turn."),
    )
}
