use crate::helpers::*;
use crate::ids::FIREWAKE_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Firewake Sliver: All Sliver creatures have haste.
// All Slivers have "{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREWAKE_SLIVER,
        "Firewake Sliver",
        "{1}{R}{G}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver"),
        Keyword::Haste,
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Mana(cost("{1}")), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::creature().subtype("Sliver"))],
                Effect::pump(0, 2, 2),
            )
            .with_text("{1}, Sacrifice this permanent: Target Sliver creature gets +2/+2 until end of turn."),
        ),
    }))
}
