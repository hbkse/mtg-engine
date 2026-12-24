use crate::ids::RAZORJAW_ONI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Razorjaw Oni: Black creatures can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORJAW_ONI,
        "Razorjaw Oni",
        "{3}{B}",
        &["Demon", "Spirit"],
        4,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().color(Color::Black),
        restriction: Restriction::CantBlock,
    }))
}
