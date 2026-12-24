use crate::helpers::*;
use crate::ids::IRONCLAW_BUZZARDIERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ironclaw Buzzardiers: This creature can't block creatures with power 2 or greater.
// {R}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONCLAW_BUZZARDIERS,
        "Ironclaw Buzzardiers",
        "{2}{R}",
        &["Orc", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().min_power(2)),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{R}"))],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{R}: This creature gains flying until end of turn."),
    )
}
