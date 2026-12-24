use crate::ids::HARMONIC_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harmonic Sliver: All Slivers have "When this permanent enters, destroy target artifact or enchantment."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARMONIC_SLIVER,
        "Harmonic Sliver",
        "{1}{G}{W}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this permanent enters, destroy target artifact or enchantment."),
        ),
    }))
}
