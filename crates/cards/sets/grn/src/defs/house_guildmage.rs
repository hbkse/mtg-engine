use crate::helpers::*;
use crate::ids::HOUSE_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// House Guildmage: {1}{U}, {T}: Target creature doesn't untap during its controller's next untap step.
// {2}{B}, {T}: Surveil 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOUSE_GUILDMAGE,
        "House Guildmage",
        "{U}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        )
        .with_text(
            "{1}{U}, {T}: Target creature doesn't untap during its controller's next untap step.",
        ),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{B}"), Cost::Tap], vec![], Effect::surveil(2))
            .with_text("{2}{B}, {T}: Surveil 2."),
    )
}
