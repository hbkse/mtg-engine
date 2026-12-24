use crate::helpers::ice_age::doesnt_untap;
use crate::ids::ROOTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Roots: Enchant creature without flying
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ROOTS,
        "Roots",
        "{3}{G}",
        ObjectFilter::creature().without_keyword(Keyword::Flying),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, tap enchanted creature."),
    )
    .with_ability(doesnt_untap(ObjectFilter::attached()))
}
