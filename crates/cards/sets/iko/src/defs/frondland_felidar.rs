use crate::helpers::*;
use crate::ids::FRONDLAND_FELIDAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frondland Felidar: Vigilance
// Creatures you control with vigilance have "{1}, {T}: Tap target creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONDLAND_FELIDAR,
        "Frondland Felidar",
        "{2}{G}{W}",
        &["Cat", "Beast"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_keyword(Keyword::Vigilance),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Tap target creature."),
        ),
    }))
}
