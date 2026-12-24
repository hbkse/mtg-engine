use crate::ids::UNCONTROLLED_INFESTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Uncontrolled Infestation: Enchant nonbasic land
// When enchanted land becomes tapped, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNCONTROLLED_INFESTATION,
        "Uncontrolled Infestation",
        "{1}{R}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted land becomes tapped, destroy it."),
    )
}
