use crate::helpers::*;
use crate::ids::PREDATOR_FLAGSHIP;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Predator, Flagship: {2}: Target creature gains flying until end of turn.
// {5}, {T}: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PREDATOR_FLAGSHIP, "Predator, Flagship", "{5}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("{2}: Target creature gains flying until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{5}, {T}: Destroy target creature with flying."),
        )
}
