use crate::ids::GLOOMSHRIEKER;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gloomshrieker: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, return target permanent card from your graveyard to your hand.
// If this creature would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLOOMSHRIEKER,
        "Gloomshrieker",
        "{1}{B}{G}",
        &["Cat", "Beast"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent card from your graveyard to your hand."),
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Exile,
    }))
}
