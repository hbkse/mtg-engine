use crate::ids::WAKENING_SUNS_AVATAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wakening Sun's Avatar: When this creature enters, if you cast it from your hand, destroy all non-Dinosaur creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKENING_SUNS_AVATAR,
        "Wakening Sun's Avatar",
        "{5}{W}{W}{W}",
        &["Dinosaur", "Avatar"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_subtype("Dinosaur"),
            )),
        )
        .with_text("When this creature enters, if you cast it from your hand, destroy all non-Dinosaur creatures."),
    )
}
