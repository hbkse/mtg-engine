use crate::ids::VEDALKEN_AETHERMAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vedalken Aethermage: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, return target Sliver to its owner's hand.
// Wizardcycling {3} ({3}, Discard this card: Search your library for a Wizard card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_AETHERMAGE,
        "Vedalken Aethermage",
        "{1}{U}",
        &["Vedalken", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Sliver"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target Sliver to its owner's hand."),
    )
    .with_ability(Ability::typecycling("Wizard", "{3}"))
}
