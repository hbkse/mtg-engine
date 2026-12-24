use crate::helpers::*;
use crate::ids::VIASHINO_BRANCHRIDER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Viashino Branchrider: Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
// Haste
// If this creature was kicked, it enters with two +1/+1 counters on it.
// {2}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_BRANCHRIDER,
        "Viashino Branchrider",
        "{R}",
        &["Lizard", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .with_keywords(&[Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
}
