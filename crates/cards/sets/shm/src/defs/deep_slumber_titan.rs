use crate::ids::DEEP_SLUMBER_TITAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deep-Slumber Titan: This creature enters tapped.
// This creature doesn't untap during your untap step.
// Whenever this creature is dealt damage, untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEP_SLUMBER_TITAN,
        "Deep-Slumber Titan",
        "{2}{R}{R}",
        &["Giant", "Warrior"],
        7,
        7,
    )
    .with_ability(Ability::enters_tapped())
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever this creature is dealt damage, untap it."),
    )
}
