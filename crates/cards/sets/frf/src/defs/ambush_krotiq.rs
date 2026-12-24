use crate::helpers::*;
use crate::ids::AMBUSH_KROTIQ;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ambush Krotiq: Trample
// When this creature enters, return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBUSH_KROTIQ, "Ambush Krotiq", "{5}{G}", &["Insect"], 5, 5)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control().other(), 1).named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return another creature you control to its owner's hand."),
    )
}
