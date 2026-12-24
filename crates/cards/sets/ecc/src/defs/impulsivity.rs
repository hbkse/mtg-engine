use crate::ids::IMPULSIVITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Impulsivity: When this creature enters, you may cast target instant or sorcery card from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
// Encore {7}{R}{R} ({7}{R}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPULSIVITY,
        "Impulsivity",
        "{6}{R}",
        &["Elemental", "Incarnation"],
        7,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::may_cast(Objects::Target(0), true).exiled_instead_of_graveyard(),
        )
        .with_text("When this creature enters, you may cast target instant or sorcery card from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead."),
    )
    .with_ability(Ability::encore("{7}{R}{R}"))
}
