use crate::helpers::*;
use crate::ids::PIP_BOY_3000;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pip-Boy 3000: Whenever equipped creature attacks, choose one —
// • Sort Inventory — Draw a card, then discard a card.
// • Pick a Perk — Put a +1/+1 counter on that creature.
// • Check Map — Untap up to two target lands.
// Equip {2}
pub fn card() -> CardDefinition {
    let land =
        || TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).optional();
    CardDefinition::equipment(PIP_BOY_3000, "Pip-Boy 3000", "{1}", "{2}").with_ability(
    Ability::triggered_modal(
        Trigger::attacks(ObjectFilter::attached()),
        None,
        vec![
            (vec![], draw_then_discard(1, 1)),
            // "That creature" is the one that attacked, wherever the
            // Equipment is by then (608.2k).
            (vec![], plus_one_counter_on(Objects::Triggering)),
            (vec![land(), land()], Effect::Untap(Objects::EachTarget)),
        ],
        false,
    )
    .with_text("Whenever equipped creature attacks, choose one —\n• Sort Inventory — Draw a card, then discard a card.\n• Pick a Perk — Put a +1/+1 counter on that creature.\n• Check Map — Untap up to two target lands."),
)
}
