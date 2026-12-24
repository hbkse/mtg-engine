use crate::ids::EZURIS_ARCHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezuri's Archers: Reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature with flying, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZURIS_ARCHERS,
        "Ezuri's Archers",
        "{G}",
        &["Elf", "Archer"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            },
            vec![],
            Effect::pump_self(3, 0),
        )
        .with_text("Whenever this creature blocks a creature with flying, this creature gets +3/+0 until end of turn."),
    )
}
