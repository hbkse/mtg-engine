use crate::ids::LEY_WEAVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ley Weaver: Partner with Lore Weaver (When this creature enters, target player may put Lore Weaver into their hand from their library, then shuffle.)
// {T}: Untap two target lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEY_WEAVER,
        "Ley Weaver",
        "{3}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    // Rule 702.124j.
    .partner_with("Lore Weaver")
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .different_from_target(0),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{T}: Untap two target lands."),
    )
}
