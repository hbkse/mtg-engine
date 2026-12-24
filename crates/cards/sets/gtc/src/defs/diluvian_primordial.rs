use crate::ids::DILUVIAN_PRIMORDIAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Diluvian Primordial: Flying
// When this creature enters, for each opponent, you may cast up to one target instant or sorcery card from that player's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DILUVIAN_PRIMORDIAL,
        "Diluvian Primordial",
        "{5}{U}{U}",
        &["Avatar"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .owned_by(ControllerFilter::Opponent),
            )
            .up_to(Amount::Fixed(1))],
            Effect::cast_any_number(Objects::Target(0), true).exiled_instead_of_graveyard(),
        )
        .with_text("When this creature enters, for each opponent, you may cast up to one target instant or sorcery card from that player's graveyard without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it instead."),
    )
}
