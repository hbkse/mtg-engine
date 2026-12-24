use crate::helpers::*;
use crate::ids::DEVOTED_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Devoted Paladin: Beacon of Hope — When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEVOTED_PALADIN, "Devoted Paladin", "{4}{W}", &["Orc", "Knight"], 4, 4)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::seq(vec![
            pump_team(1, 1),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Vigilance),
        ]),
    )
    .with_text("Beacon of Hope — When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn."))
}
