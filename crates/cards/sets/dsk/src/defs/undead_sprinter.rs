use crate::ids::UNDEAD_SPRINTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Undead Sprinter: Trample, haste
// You may cast this card from your graveyard if a non-Zombie creature died this turn. If you do, this creature enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_SPRINTER,
        "Undead Sprinter",
        "{B}{R}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::Keyword(Keyword::Trample))
    .with_ability(Ability::Keyword(Keyword::Haste))
    // Rule 601.3: a permission to cast it from the graveyard while a
    // non-Zombie creature has died this turn (judged as it last
    // existed, 603.10a).
    .with_ability(Ability::CastFromGraveyardIf(Condition::happened_this_turn(
        EventFilter::dies(ObjectFilter::creature().not_subtype("Zombie")),
    )))
    // Rule 614.1c: "if you do", it enters with the counter.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::CastByItsPermission),
    }))
}
