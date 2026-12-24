use crate::ids::LEERY_FOGBEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Leery Fogbeast: Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEERY_FOGBEAST, "Leery Fogbeast", "{2}{G}", &["Beast"], 4, 2)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::this_turn_only(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: None,
                    amount: PreventionAmount::All,
                    then: None,
                }),
            )
            .with_text("Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn."),
        )
}
