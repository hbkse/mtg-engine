use crate::helpers::*;
use crate::ids::NIRKANA_REVENANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Nirkana Revenant: Whenever you tap a Swamp for mana, add an additional {B}.
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIRKANA_REVENANT,
        "Nirkana Revenant",
        "{4}{B}{B}",
        &["Vampire", "Shade"],
        4,
        4,
    )
    .with_ability(
        // Rule 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().subtype("Swamp").you_control()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
        )
        .with_text("Whenever you tap a Swamp for mana, add an additional {B}."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
