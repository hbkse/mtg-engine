use crate::ids::ANCESTRAL_STATUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ancestral Statue: When this creature enters, return a nonland permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCESTRAL_STATUE, "Ancestral Statue", "{4}", &["Golem"], 3, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().not_type(CardType::Land),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]))
            .with_text("When this creature enters, return a nonland permanent you control to its owner's hand."),
        )
}
