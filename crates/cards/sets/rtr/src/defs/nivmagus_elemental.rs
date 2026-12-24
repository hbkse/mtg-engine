use crate::helpers::*;
use crate::ids::NIVMAGUS_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Nivmagus Elemental: Exile an instant or sorcery spell you control: Put two +1/+1 counters on this creature. (That spell won't resolve.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIVMAGUS_ELEMENTAL,
        "Nivmagus Elemental",
        "{U/R}",
        &["Elemental"],
        1,
        2,
    )
    // Rules 118.3 / 601.2h: a spell on the stack, exiled as the cost is
    // paid; it leaves the stack and won't resolve.
    .with_ability(
        Ability::activated(
            vec![Cost::ExileMatching(
                ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .you_control(),
            )],
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Exile an instant or sorcery spell you control: Put two +1/+1 counters on this creature."),
    )
}
