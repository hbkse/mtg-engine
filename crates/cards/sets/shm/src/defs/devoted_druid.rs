use crate::ids::DEVOTED_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Devoted Druid: {T}: Add {G}.
// Put a -1/-1 counter on this creature: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_DRUID,
        "Devoted Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        0,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(
        Ability::activated(
            vec![Cost::PutCounter {
                counter: CounterKind::MinusOneMinusOne,
                count: 1,
            }],
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Put a -1/-1 counter on this creature: Untap this creature."),
    )
}
