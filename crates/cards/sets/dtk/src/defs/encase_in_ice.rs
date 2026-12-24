use crate::ids::ENCASE_IN_ICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Encase in Ice: Flash (You may cast this spell any time you could cast an instant.)
// Enchant red or green creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENCASE_IN_ICE,
        "Encase in Ice",
        "{1}{U}",
        ObjectFilter::creature()
            .color(Color::Red)
            .color(Color::Green),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Attached))
            .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
