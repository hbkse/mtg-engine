use crate::ids::ARMY_ANTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Army Ants: {T}, Sacrifice a land: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMY_ANTS, "Army Ants", "{1}{B}{R}", &["Insect"], 1, 1).with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice a land: Destroy target land."),
    )
}
