use crate::ids::ELEMENTAL_RESONANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Elemental Resonance: Enchant permanent
// At the beginning of your first main phase, add mana equal to enchanted permanent's mana cost. (Mana cost includes color. If a mana symbol has multiple colors, choose one.)
// Rules 106.8-106.10: hybrid symbols add a chosen half, Phyrexian
// symbols their color, generic symbols colorless mana.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELEMENTAL_RESONANCE,
        "Elemental Resonance",
        "{2}{G}{G}",
        ObjectFilter::permanent(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::ManaCostOf(Objects::Attached),
                restriction: None,
                rider: None,
                persistent: false,
            },
        )
        .with_text("At the beginning of your first main phase, add mana equal to enchanted permanent's mana cost."),
    )
}
