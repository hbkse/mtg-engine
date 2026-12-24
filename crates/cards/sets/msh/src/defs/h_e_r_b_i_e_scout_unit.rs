use crate::ids::H_E_R_B_I_E_SCOUT_UNIT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// H.E.R.B.I.E. Scout Unit: Flying
// When this creature enters, draw a card, then you may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        H_E_R_B_I_E_SCOUT_UNIT,
        "H.E.R.B.I.E. Scout Unit",
        "{4}",
        &["Robot", "Scout"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, draw a card, then you may put a land card from your hand onto the battlefield tapped."),
    )
}
