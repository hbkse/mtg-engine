use crate::ids::TELEKINETIC_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Telekinetic Sliver: All Slivers have "{T}: Tap target permanent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TELEKINETIC_SLIVER,
        "Telekinetic Sliver",
        "{2}{U}{U}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{T}: Tap target permanent."),
        ),
    }))
}
