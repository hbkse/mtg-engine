use crate::ids::OBSTINATE_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Obstinate Gargoyle: This creature has flying as long as it's modified. (Equipment, Auras you control, and counters are modifications.)
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSTINATE_GARGOYLE,
        "Obstinate Gargoyle",
        "{1}{W}{B}",
        &["Gargoyle"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    // Rule 700.9: modified.
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().modified(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
    .with_ability(Ability::persist())
}
