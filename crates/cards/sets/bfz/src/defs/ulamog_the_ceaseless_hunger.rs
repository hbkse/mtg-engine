use crate::ids::ULAMOG_THE_CEASELESS_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ulamog, the Ceaseless Hunger: When you cast this spell, exile two target permanents.
// Indestructible
// Whenever Ulamog attacks, defending player exiles the top twenty cards of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULAMOG_THE_CEASELESS_HUNGER,
        "Ulamog, the Ceaseless Hunger",
        "{10}",
        &["Eldrazi"],
        10,
        10,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(ObjectFilter::permanent()).exactly(Amount::Fixed(2))],
            Effect::exile(Objects::EachTarget),
        )
        .with_text("When you cast this spell, exile two target permanents."),
    )
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::DefendingPlayer,
                count: Box::new(Amount::Fixed(20)),
            }),
        )
        .with_text("Whenever Ulamog attacks, defending player exiles the top twenty cards of their library."),
    )
}
