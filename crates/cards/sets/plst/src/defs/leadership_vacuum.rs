use crate::ids::LEADERSHIP_VACUUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Leadership Vacuum: Target player returns each commander they control from the battlefield to the command zone.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEADERSHIP_VACUUM, "Leadership Vacuum", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 903.3: a commander is a designation of the card; outside
            // a Commander game there is none.
            Effect::PutIntoCommandZone(Objects::Matching(
                ObjectFilter::permanent()
                    .commander()
                    .controlled_by_target(0),
            )),
            Effect::draw(1),
        ]),
    )
}
