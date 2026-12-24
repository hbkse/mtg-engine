use crate::ids::CRYSTAL_SPRAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Crystal Spray: Change the text of target spell or permanent by replacing all instances of one color word with another or one basic land type with another until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRYSTAL_SPRAY, "Crystal Spray", "{2}{U}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell()),
            TargetFilter::Object(ObjectFilter::permanent()),
        ]))],
        Effect::seq(vec![
            // Rules 612.1 / 611.2a: either kind of word, this turn.
            Effect::change_text_until_end_of_turn(Objects::Target(0), None),
            Effect::draw(1),
        ]),
    )
}
