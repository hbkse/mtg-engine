use crate::helpers::*;
use crate::ids::LYSE_HEXT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Lyse Hext: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Noncreature spells you cast cost {1} less to cast.
// As long as you've cast two or more noncreature spells this turn, Lyse Hext has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYSE_HEXT,
        "Lyse Hext",
        "{1}{W}{U}",
        &["Human", "Rebel", "Monk"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: noncreature_spell(),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::cast(Who::You, noncreature_spell()),
                window: Window::ThisTurn,
            },
            n: 2,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
