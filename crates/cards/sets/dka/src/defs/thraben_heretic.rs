use crate::ids::THRABEN_HERETIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thraben Heretic: {T}: Exile target creature card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_HERETIC,
        "Thraben Heretic",
        "{1}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{T}: Exile target creature card from a graveyard."),
    )
}
