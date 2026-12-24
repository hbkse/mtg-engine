use crate::ids::WRATH_OF_MARIT_LAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wrath of Marit Lage: When this enchantment enters, tap all red creatures.
// Red creatures don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    let red_creatures = || ObjectFilter::creature().color(Color::Red);
    CardDefinition::enchantment(WRATH_OF_MARIT_LAGE, "Wrath of Marit Lage", "{3}{U}{U}")
        .with_ability(
            Ability::when_enters(Effect::Tap(Objects::Matching(red_creatures())))
                .with_text("When this enchantment enters, tap all red creatures."),
        )
        // Rule 502.3: they stay tapped in the untap step.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: red_creatures(),
            restriction: Restriction::DoesntUntap,
        }))
}
