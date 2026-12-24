use crate::ids::ESPERZOA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Esperzoa: Flying
// At the beginning of your upkeep, return an artifact you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ESPERZOA, "Esperzoa", "{2}{U}", &["Jellyfish"], 4, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                        1,
                    ).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("At the beginning of your upkeep, return an artifact you control to its owner's hand."),
        )
}
