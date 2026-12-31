use crate::ids::PACK_LEADER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pack Leader: Other Dogs you control get +1/+1.
// Whenever this creature attacks, prevent all combat damage that would be dealt this turn to Dogs you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PACK_LEADER, "Pack Leader", "{1}{W}", &["Dog"], 2, 2)
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Dog").you_control().other(),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rules 615.1a, 611.2c: a prevention effect for the rest of
                // the turn, judging "Dogs you control" as damage would be
                // dealt.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                        combat: Some(true),
                        to: Some(ObjectFilter::permanent().subtype("Dog").you_control()),
                        to_player: None,
                        from: None,
                        amount: Default::default(),
                        then: None,
                    })]),
            )
            .with_text("Whenever this creature attacks, prevent all combat damage that would be dealt this turn to Dogs you control."),
        )
}
