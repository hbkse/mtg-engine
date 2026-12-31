use crate::helpers::*;
use crate::ids::DUSKBORNE_SKYMARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Duskborne Skymarcher: Flying
// {W}, {T}: Target attacking Vampire gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKBORNE_SKYMARCHER,
        "Duskborne Skymarcher",
        "{W}",
        &["Vampire", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().attacking().subtype("Vampire"),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("{W}, {T}: Target attacking Vampire gets +1/+1 until end of turn."),
    )
}
