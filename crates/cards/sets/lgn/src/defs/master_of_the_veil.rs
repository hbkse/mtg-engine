use crate::helpers::*;
use crate::ids::MASTER_OF_THE_VEIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Master of the Veil: Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may turn target creature with a morph ability face down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_THE_VEIL,
        "Master of the Veil",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword_ability(KeywordAbility::Morph, true),
        )],
        may(Effect::TurnFaceDown(Objects::Target(0))),
        "When this creature is turned face up, you may turn target creature with a morph ability face down.",
    ))
}
