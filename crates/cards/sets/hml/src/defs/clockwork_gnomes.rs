use crate::helpers::*;
use crate::ids::CLOCKWORK_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Clockwork Gnomes: {3}, {T}: Regenerate target artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOCKWORK_GNOMES,
        "Clockwork Gnomes",
        "{4}",
        &["Gnome"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{3}, {T}: Regenerate target artifact creature."),
    )
}
