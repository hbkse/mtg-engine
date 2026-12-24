use crate::helpers::*;
use crate::ids::APOTHECARY_GEIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Apothecary Geist: Flying
// When this creature enters, if you control another Spirit, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APOTHECARY_GEIST,
        "Apothecary Geist",
        "{3}{W}",
        &["Spirit"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(ObjectFilter::permanent().subtype("Spirit").other()),
            vec![],
            Effect::gain_life(3),
        )
        .with_text("When this creature enters, if you control another Spirit, you gain 3 life."),
    )
}
