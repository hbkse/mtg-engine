use crate::helpers::*;
use crate::ids::TRIBAL_FORCEMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tribal Forcemage: Morph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, creatures of the creature type of your choice get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIBAL_FORCEMAGE,
        "Tribal Forcemage",
        "{1}{G}",
        &["Elf", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::morph("{1}{G}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCreatureType,
            pump_and_grant(
                Objects::Matching(ObjectFilter::creature().chosen_type()),
                2,
                2,
                Keyword::Trample,
            ),
        ]),
        "When this creature is turned face up, creatures of the creature type of your choice get +2/+2 and gain trample until end of turn.",
    ))
}
