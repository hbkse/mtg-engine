use crate::ids::FALL_FROM_FAVOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fall from Favor: Enchant creature
// When this Aura enters, tap enchanted creature and you become the monarch.
// Enchanted creature doesn't untap during its controller's untap step unless that player is the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FALL_FROM_FAVOR,
        "Fall from Favor",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::become_monarch(PlayerRef::Controller),
        ]))
        .with_text("When this Aura enters, tap enchanted creature and you become the monarch."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::is_the_monarch(
            PlayerRef::ControllerOfAttached,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        },
    ))
}
