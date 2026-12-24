use crate::helpers::*;
use crate::ids::BLADED_AMBASSADOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bladed Ambassador: This creature enters with an oil counter on it.
// {1}, Remove an oil counter from this creature: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADED_AMBASSADOR,
        "Bladed Ambassador",
        "{1}{W}",
        &["Phyrexian", "Soldier"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("{1}, Remove an oil counter from this creature: This creature gains indestructible until end of turn."),
    )
}
