use crate::helpers::*;
use crate::ids::ANGEL_OF_THE_RUINS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Angel of the Ruins: Flying
// When this creature enters, exile up to two target artifacts and/or enchantments.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_THE_RUINS,
        "Angel of the Ruins",
        "{5}{W}{W}",
        &["Angel"],
        5,
        7,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).up_to(Amount::Fixed(2))],
            Effect::exile(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, exile up to two target artifacts and/or enchantments.",
        ),
    )
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
