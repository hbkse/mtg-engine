use crate::helpers::*;
use crate::ids::SAGE_OF_THE_INWARD_EYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sage of the Inward Eye: Flying
// Whenever you cast a noncreature spell, creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAGE_OF_THE_INWARD_EYE, "Sage of the Inward Eye", "{2}{U}{R}{W}", &["Djinn", "Wizard"], 3, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Lifelink),
        )
        .with_text("Whenever you cast a noncreature spell, creatures you control gain lifelink until end of turn."),
    )
}
