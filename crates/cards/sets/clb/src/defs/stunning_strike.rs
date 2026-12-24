use crate::ids::STUNNING_STRIKE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stunning Strike: Flash
// Enchant creature
// When this Aura enters, tap enchanted creature and remove it from combat.
// As long as enchanted creature isn't legendary, it doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STUNNING_STRIKE,
        "Stunning Strike",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::RemoveFromCombat(Objects::Attached),
        ]))
        .with_text("When this Aura enters, tap enchanted creature and remove it from combat."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().not_supertype(Supertype::Legendary),
        restriction: Restriction::DoesntUntap,
    }))
}
