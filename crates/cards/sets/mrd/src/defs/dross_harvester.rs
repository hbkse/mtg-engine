use crate::helpers::*;
use crate::ids::DROSS_HARVESTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Dross Harvester: Protection from white
// At the beginning of your end step, you lose 4 life.
// Whenever a creature dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROSS_HARVESTER,
        "Dross Harvester",
        "{1}{B}{B}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            lose(4, PlayerRef::Controller),
        )
        .with_text("At the beginning of your end step, you lose 4 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever a creature dies, you gain 2 life."),
    )
}
