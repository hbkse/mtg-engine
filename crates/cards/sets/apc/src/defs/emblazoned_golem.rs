use crate::ids::EMBLAZONED_GOLEM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mana::{Color, XMana};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Emblazoned Golem: Kicker {X} (You may pay an additional {X} as you cast this spell.)
// Spend only colored mana on X. No more than one mana of each color may be spent this way.
// If this creature was kicked, it enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBLAZONED_GOLEM,
        "Emblazoned Golem",
        "{2}",
        &["Golem"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::kicker("{X}"))
    .with_ability(Ability::SpendOnlyColorOnX(
        XMana::only(&Color::ALL).one_of_each(),
    ))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: Some(Condition::Kicked),
    }))
}
