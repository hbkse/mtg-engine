use crate::helpers::*;
use crate::ids::DEEP_FOREST_HERMIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Deep Forest Hermit: Vanishing 3 (This creature enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature enters, create four 1/1 green Squirrel creature tokens.
// Squirrels you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_FOREST_HERMIT,
        "Deep Forest Hermit",
        "{3}{G}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .vanishing(Some(3))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mh1", token_ids::SQUIRREL), 4))
            .with_text(
                "When this creature enters, create four 1/1 green Squirrel creature tokens.",
            ),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Squirrel").you_control(),
        1,
        1,
    ))
}
