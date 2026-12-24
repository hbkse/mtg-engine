use crate::helpers::*;
use crate::ids::SILKBIND_FAERIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silkbind Faerie: Flying
// {1}{W/U}, {Q}: Tap target creature. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILKBIND_FAERIE,
        "Silkbind Faerie",
        "{2}{W/U}",
        &["Faerie", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W/U}"), Cost::Untap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W/U}, {Q}: Tap target creature."),
    )
}
