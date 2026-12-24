use crate::ids::ANGELIC_PAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angelic Page: Flying
// {T}: Target attacking or blocking creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_PAGE,
        "Angelic Page",
        "{1}{W}",
        &["Angel", "Spirit"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}: Target attacking or blocking creature gets +1/+1 until end of turn."),
    )
}
