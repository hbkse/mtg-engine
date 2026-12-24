use crate::helpers::*;
use crate::ids::ERRANT_STREET_ARTIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Errant, Street Artist: Flash
// Defender, haste
// {1}{U}, {T}: Copy target spell you control that wasn't cast. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRANT_STREET_ARTIST,
        "Errant, Street Artist",
        "{U}",
        &["Human", "Rogue"],
        0,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Defender, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .you_control()
                    .with(Predicate::Not(Box::new(Predicate::WasCast))),
            )],
            // Rule 707.10c: the copy's controller may choose new targets.
            Effect::copy_spell(0),
        )
        .with_text("{1}{U}, {T}: Copy target spell you control that wasn't cast. You may choose new targets for the copy."),
    )
}
