use crate::helpers::*;
use crate::ids::THREEFOLD_THUNDERHULK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Threefold Thunderhulk: This creature enters with three +1/+1 counters on it.
// Whenever this creature enters or attacks, create a number of 1/1 colorless Gnome artifact creature tokens equal to its power.
// {2}, Sacrifice another artifact: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREEFOLD_THUNDERHULK,
        "Threefold Thunderhulk",
        "{7}",
        &["Gnome"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("lci", token_ids::GNOME),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("Whenever this creature enters or attacks, create a number of 1/1 colorless Gnome artifact creature tokens equal to its power."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{2}, Sacrifice another artifact: Put a +1/+1 counter on this creature."),
    )
}
