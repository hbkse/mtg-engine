use crate::ids::DARKSTEEL_GARRISON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Darksteel Garrison: Fortified land has indestructible.
// Whenever fortified land becomes tapped, target creature gets +1/+1 until end of turn.
// Fortify {3} ({3}: Attach to target land you control. Fortify only as a sorcery. This card enters unattached and stays on the battlefield if the land leaves.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_GARRISON, "Darksteel Garrison", "{2}")
        .with_subtypes(&["Fortification"])
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Indestructible))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached()),
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("Whenever fortified land becomes tapped, target creature gets +1/+1 until end of turn."),
        )
        .with_ability(Ability::fortify("{3}"))
}
