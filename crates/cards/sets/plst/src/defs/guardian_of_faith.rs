use crate::helpers::*;
use crate::ids::GUARDIAN_OF_FAITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guardian of Faith: Flash
// Vigilance
// When this creature enters, any number of other target creatures you control phase out. (Treat them and anything attached to them as though they don't exist until their controller's next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_OF_FAITH, "Guardian of Faith", "{1}{W}{W}", &["Spirit", "Knight"], 3, 2)
    .with_keywords(&[Keyword::Flash, Keyword::Vigilance])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(creatures_you_control().other()).any_number()],
        Effect::phase_out(Objects::EachTarget),
    )
    .with_text("When this creature enters, any number of other target creatures you control phase out."))
}
