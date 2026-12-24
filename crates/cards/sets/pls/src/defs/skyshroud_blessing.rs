use crate::ids::SKYSHROUD_BLESSING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Blessing: All lands gain shroud until end of turn. (They can't be the targets of spells or abilities.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKYSHROUD_BLESSING, "Skyshroud Blessing", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land)),
                Keyword::Shroud,
            ),
            Effect::draw(1),
        ]),
    )
}
