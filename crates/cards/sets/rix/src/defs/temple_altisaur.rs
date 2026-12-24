use crate::ids::TEMPLE_ALTISAUR;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Temple Altisaur: If a source would deal damage to another Dinosaur you control, prevent all but 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPLE_ALTISAUR,
        "Temple Altisaur",
        "{4}{W}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(
            ObjectFilter::permanent()
                .subtype("Dinosaur")
                .you_control()
                .other(),
        ),
        to_player: None,
        from: None,
        amount: PreventionAmount::AllBut(1),
        then: None,
    }))
}
