use crate::helpers::*;
use crate::ids::PULL_THROUGH_THE_WEFT;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pull Through the Weft: Return up to two target nonland permanent cards from your graveyard to your hand, then return up to two target land cards from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    let nonland = || TargetSpec::object(nonland_permanent_card_in_your_graveyard()).optional();
    let land = || {
        TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(Land)).optional()
    };
    let to_battlefield = |i| Effect::PutOntoBattlefield {
        what: Objects::Target(i),
        owner_controls: true,
        under: None,
        attached_to: None,
        tapped: true,
        counters: vec![],
    };
    CardDefinition::sorcery(PULL_THROUGH_THE_WEFT, "Pull Through the Weft", "{3}{G}{G}").spell(
        // Rule 115.3: two instances of the word "target", up to two each.
        vec![nonland(), nonland(), land().separate_word(), land()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
            to_battlefield(2),
            to_battlefield(3),
        ]),
    )
}
