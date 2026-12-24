use crate::helpers::*;
use crate::ids::MALFUNCTION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Malfunction: Enchant artifact or creature
// When this Aura enters, tap enchanted permanent.
// Enchanted permanent doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MALFUNCTION, "Malfunction", "{3}{U}", artifact_or_creature())
        .with_ability(
            Ability::when_enters(Effect::Tap(Objects::Attached))
                .with_text("When this Aura enters, tap enchanted permanent."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
