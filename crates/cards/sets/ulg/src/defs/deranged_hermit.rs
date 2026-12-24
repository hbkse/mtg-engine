use crate::helpers::*;
use crate::ids::DERANGED_HERMIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Deranged Hermit: Echo {3}{G}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, create four 1/1 green Squirrel creature tokens.
// Squirrel creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DERANGED_HERMIT,
        "Deranged Hermit",
        "{3}{G}{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::echo("{3}{G}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 4),
        )
        .with_text("When this creature enters, create four 1/1 green Squirrel creature tokens."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().subtype("Squirrel"),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
}
