use crate::helpers::*;
use crate::ids::MOIRA_BROWN_GUIDE_AUTHOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moira Brown, Guide Author: When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland Survival Guide with "Equipped creature gets +1/+1 for each quest counter among permanents you control" and equip {1}.
// Whenever you attack, put a quest counter on target nonland permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOIRA_BROWN_GUIDE_AUTHOR, "Moira Brown, Guide Author", "{1}{R}{W}", &["Human", "Citizen"], 2, 3).legendary().with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::create_tokens(token("pip", token_ids::WASTELAND_SURVIVAL_GUIDE), 1)).with_text(r#"When Moira Brown enters, create a colorless Book Equipment artifact token named Wasteland Survival Guide with "Equipped creature gets +1/+1 for each quest counter among permanents you control" and equip {1}."#)).with_ability(Ability::triggered(Trigger::attack(Who::You, 1), vec![TargetSpec::object(nonland_permanent().you_control())], put_counters(Objects::Target(0), named("quest"), 1)).with_text("Whenever you attack, put a quest counter on target nonland permanent you control."))
}
