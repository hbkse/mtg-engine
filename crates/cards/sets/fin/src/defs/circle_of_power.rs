use crate::helpers::*;
use crate::ids::CIRCLE_OF_POWER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Circle of Power: You draw two cards and you lose 2 life. Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
// Wizards you control get +1/+0 and gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    let wizards = || creatures_you_control().subtype("Wizard");
    CardDefinition::sorcery(CIRCLE_OF_POWER, "Circle of Power", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
            Effect::create_tokens(token("fin", token_ids::WIZARD_0_1_BLACK), 1),
            // Rule 611.2c: the Wizards you control as it resolves, the new
            // token included.
            pump_all(wizards(), Amount::Fixed(1)),
            Effect::gain_keyword(Objects::Matching(wizards()), Lifelink),
        ]),
    )
}
