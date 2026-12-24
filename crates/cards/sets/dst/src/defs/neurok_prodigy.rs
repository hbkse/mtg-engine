use crate::ids::NEUROK_PRODIGY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Neurok Prodigy: Flying
// Discard an artifact card: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEUROK_PRODIGY,
        "Neurok Prodigy",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().with_type(CardType::Artifact),
            )],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Discard an artifact card: Return this creature to its owner's hand."),
    )
}
