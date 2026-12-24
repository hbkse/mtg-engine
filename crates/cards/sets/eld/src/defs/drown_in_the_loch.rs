use crate::helpers::*;
use crate::ids::DROWN_IN_THE_LOCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Drown in the Loch: Choose one —
// • Counter target spell with mana value less than or equal to the number of cards in its controller's graveyard.
// • Destroy target creature with mana value less than or equal to the number of cards in its controller's graveyard.
pub fn card() -> CardDefinition {
    // Rules 202.3 / 608.2h: the bound is counted for each candidate, in its
    // own controller's graveyard.
    let at_most_its_graveyard = |f: ObjectFilter| {
        f.max_mana_value_amount(count(
            ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ItsController),
        ))
    };
    CardDefinition::instant(DROWN_IN_THE_LOCH, "Drown in the Loch", "{U}{B}").modal(vec![
        (
            vec![TargetSpec::object(at_most_its_graveyard(
                ObjectFilter::spell(),
            ))],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(at_most_its_graveyard(
                ObjectFilter::creature(),
            ))],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
