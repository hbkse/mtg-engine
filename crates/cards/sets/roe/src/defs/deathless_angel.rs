use crate::helpers::*;
use crate::ids::DEATHLESS_ANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathless Angel: Flying
// {W}{W}: Target creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLESS_ANGEL,
        "Deathless Angel",
        "{4}{W}{W}",
        &["Angel"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("{W}{W}: Target creature gains indestructible until end of turn."),
    )
}
