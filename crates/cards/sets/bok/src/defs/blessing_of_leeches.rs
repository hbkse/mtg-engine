use crate::helpers::*;
use crate::ids::BLESSING_OF_LEECHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Blessing of Leeches: Flash
// Enchant creature
// At the beginning of your upkeep, you lose 1 life.
// {0}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BLESSING_OF_LEECHES,
        "Blessing of Leeches",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(1, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{0}: Regenerate enchanted creature."),
    )
}
