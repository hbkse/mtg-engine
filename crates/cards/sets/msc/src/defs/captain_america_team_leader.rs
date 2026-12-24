use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICA_TEAM_LEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain America, Team Leader: Whenever another Hero you control enters, it gains vigilance and haste until end of turn. Put a +1/+1 counter on that Hero and a +1/+1 counter on Captain America.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_AMERICA_TEAM_LEADER,
        "Captain America, Team Leader",
        "{R}{W}{U}",
        &["Human", "Soldier", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Hero")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Triggering, Keyword::Vigilance),
                Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
                plus_one_counter_on(Objects::Triggering),
                plus_one_counter_on(Objects::This),
            ]),
        )
        .with_text("Whenever another Hero you control enters, it gains vigilance and haste until end of turn. Put a +1/+1 counter on that Hero and a +1/+1 counter on Captain America."),
    )
}
