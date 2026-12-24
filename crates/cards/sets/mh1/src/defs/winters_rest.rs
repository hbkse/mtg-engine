use crate::helpers::*;
use crate::ids::WINTERS_REST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Winter's Rest: Enchant creature
// When this Aura enters, tap enchanted creature.
// As long as you control another snow permanent, enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WINTERS_REST,
        "Winter's Rest",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    // Rule 502.3: it doesn't untap.
    .with_ability(Ability::as_long_as(
        control_at_least(
            ObjectFilter::permanent()
                .supertype(Supertype::Snow)
                .you_control()
                .other(),
            1,
        ),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        },
    ))
}
