use crate::ids::TRICERATON_REGENTA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triceraton Regenta: Vigilance (Attacking doesn't cause this creature to tap.)
// Whenever this creature attacks, untap up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRICERATON_REGENTA,
        "Triceraton Regenta",
        "{2}{W}",
        &["Dinosaur", "Noble"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap up to one other target creature."),
    )
}
