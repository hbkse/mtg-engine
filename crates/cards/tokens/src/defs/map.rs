use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A Map token (rule 111.10s): a colorless Map artifact token with "{1}, {T},
/// Sacrifice this artifact: Target creature you control explores. Activate
/// only as a sorcery." (rule 701.44a).
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Map", &["Map"]).with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![
                    Cost::Mana(ManaCost::parse("{1}").unwrap()),
                    Cost::Tap,
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::explores(Objects::Target(0)),
            )
        })
        .with_text(
            "{1}, {T}, Sacrifice this artifact: Target creature you control explores. Activate only as a sorcery.",
        ),
    )
}
