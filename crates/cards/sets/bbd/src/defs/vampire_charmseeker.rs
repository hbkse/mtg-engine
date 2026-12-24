use crate::ids::VAMPIRE_CHARMSEEKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vampire Charmseeker: Assist (Another player can pay up to {6} of this spell's cost.)
// Flying
// When this creature enters, return target instant, sorcery, or creature card from a graveyard to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_CHARMSEEKER,
        "Vampire Charmseeker",
        "{6}{U}{B}",
        &["Vampire", "Wizard"],
        3,
        4,
    )
    .with_ability(Ability::assist())
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[
                    CardType::Instant,
                    CardType::Sorcery,
                    CardType::Creature,
                ]),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target instant, sorcery, or creature card from a graveyard to its owner's hand."),
    )
}
