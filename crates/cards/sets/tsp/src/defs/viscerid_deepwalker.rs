use crate::helpers::*;
use crate::ids::VISCERID_DEEPWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viscerid Deepwalker: {U}: This creature gets +1/+0 until end of turn.
// Suspend 4—{U} (Rather than cast this card from your hand, you may pay {U} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISCERID_DEEPWALKER,
        "Viscerid Deepwalker",
        "{4}{U}",
        &["Homarid", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, 0))
            .with_text("{U}: This creature gets +1/+0 until end of turn."),
    )
    .suspend(4, "{U}")
}
