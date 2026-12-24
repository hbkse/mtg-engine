use crate::ids::PSIONIC_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psionic Sliver: All Sliver creatures have "{T}: This creature deals 2 damage to any target and 3 damage to itself."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSIONIC_SLIVER,
        "Psionic Sliver",
        "{4}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        // Every player's Slivers.
        filter: ObjectFilter::creature().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(2)),
                        (DamageTo::Itself, Amount::Fixed(3)),
                    ],
                ),
            )
            .with_text("{T}: This creature deals 2 damage to any target and 3 damage to itself."),
        ),
    }))
}
