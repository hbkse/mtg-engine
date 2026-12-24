use crate::helpers::*;
use crate::ids::HERALD_OF_TORMENT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Herald of Torment: Bestow {3}{B}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Flying
// At the beginning of your upkeep, you lose 1 life.
// Enchanted creature gets +3/+3 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_TORMENT,
        "Herald of Torment",
        "{1}{B}{B}",
        &["Demon"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .bestow("{3}{B}{B}")
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            lose(1, PlayerRef::Controller),
        )
        .with_text("At the beginning of your upkeep, you lose 1 life."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
