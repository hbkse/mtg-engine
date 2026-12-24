use crate::helpers::*;
use crate::ids::YOU_FIND_THE_VILLAINS_LAIR;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// You Find the Villains' Lair: Choose one —
// • Foil Their Scheme — Counter target spell.
// • Learn Their Secrets — Draw two cards, then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOU_FIND_THE_VILLAINS_LAIR,
        "You Find the Villains' Lair",
        "{1}{U}{U}",
    )
    .modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        ),
        (vec![], Effect::seq(vec![Effect::draw(2), discard(2)])),
    ])
}
