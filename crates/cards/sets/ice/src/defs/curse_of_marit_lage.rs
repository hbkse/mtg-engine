use crate::helpers::ice_age::doesnt_untap;
use crate::ids::CURSE_OF_MARIT_LAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Curse of Marit Lage: When this enchantment enters, tap all Islands.
// Islands don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CURSE_OF_MARIT_LAGE, "Curse of Marit Lage", "{3}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent().subtype("Island"),
                )),
            )
            .with_text("When this enchantment enters, tap all Islands."),
        )
        .with_ability(doesnt_untap(ObjectFilter::permanent().subtype("Island")))
}
