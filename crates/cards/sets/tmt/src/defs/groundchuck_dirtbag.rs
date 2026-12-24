use crate::ids::GROUNDCHUCK_DIRTBAG;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Groundchuck & Dirtbag: Trample
// Whenever you tap a land for mana, add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROUNDCHUCK_DIRTBAG,
        "Groundchuck & Dirtbag",
        "{4}{G}{G}",
        &["Ox", "Mole", "Mutant"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            vec![],
            Effect::add_mana(ManaType::Green),
        )
        .with_text("Whenever you tap a land for mana, add {G}."),
    )
}
