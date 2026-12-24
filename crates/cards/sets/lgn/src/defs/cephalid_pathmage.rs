use crate::ids::CEPHALID_PATHMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cephalid Pathmage: This creature can't be blocked.
// {T}, Sacrifice this creature: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_PATHMAGE,
        "Cephalid Pathmage",
        "{2}{U}",
        &["Octopus", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}, Sacrifice this creature: Target creature can't be blocked this turn."),
    )
}
