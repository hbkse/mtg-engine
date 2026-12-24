use crate::helpers::*;
use crate::ids::PSYCHIC_TRANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychic Trance: Until end of turn, Wizards you control gain "{T}: Counter target spell."
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_TRANCE, "Psychic Trance", "{2}{U}{U}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(of_type("Wizard").you_control()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::spell()],
                Effect::counter(0),
            )
            .with_text("{T}: Counter target spell."),
        ),
    )
}
