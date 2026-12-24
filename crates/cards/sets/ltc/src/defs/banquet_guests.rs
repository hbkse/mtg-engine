use crate::helpers::*;
use crate::ids::BANQUET_GUESTS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Banquet Guests: Affinity for Foods (This spell costs {1} less to cast for each Food you control.)
// Trample
// This creature enters with twice X +1/+1 counters on it.
// {2}, Sacrifice a Food: This creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    let food = || ObjectFilter::permanent().subtype("Food");
    CardDefinition::creature(
        BANQUET_GUESTS,
        "Banquet Guests",
        "{X}{G}{W}",
        &["Halfling", "Citizen"],
        0,
        0,
    )
    .with_ability(Ability::Affinity(food()))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(Box::new(Amount::X), 2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeMatching(food().you_control())],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("{2}, Sacrifice a Food: This creature gains indestructible until end of turn."),
    )
}
