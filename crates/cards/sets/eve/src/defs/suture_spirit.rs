use crate::helpers::*;
use crate::ids::SUTURE_SPIRIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Suture Spirit: Flying
// {W/B}{W/B}{W/B}: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUTURE_SPIRIT, "Suture Spirit", "{1}{W}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{W/B}{W/B}{W/B}")],
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{W/B}{W/B}{W/B}: Regenerate target creature."),
        )
}
