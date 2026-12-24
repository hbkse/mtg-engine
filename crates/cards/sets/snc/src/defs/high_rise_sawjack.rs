use crate::ids::HIGH_RISE_SAWJACK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// High-Rise Sawjack: Reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_RISE_SAWJACK,
        "High-Rise Sawjack",
        "{2}{G}",
        &["Elf", "Citizen"],
        2,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: Some(ObjectFilter::creature().with_keyword(Flying)),
            },
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn."),
    )
}
