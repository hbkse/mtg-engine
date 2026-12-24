use crate::helpers::*;
use crate::ids::TORNADO_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tornado Elemental: When this creature enters, it deals 6 damage to each creature with flying.
// You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORNADO_ELEMENTAL,
        "Tornado Elemental",
        "{5}{G}{G}",
        &["Elemental"],
        6,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::damage(
            6,
            DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
        ))
        .with_text("When this creature enters, it deals 6 damage to each creature with flying."),
    )
    .with_ability(assigns_damage_as_though_unblocked())
}
