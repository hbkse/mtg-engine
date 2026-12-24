use crate::helpers::*;
use crate::ids::PATIENT_REBUILDING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Patient Rebuilding: At the beginning of your upkeep, target opponent mills three cards, then you draw a card for each land card put into their graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PATIENT_REBUILDING, "Patient Rebuilding", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                }.named("milled"),
                // Rule 608.2c: the land cards milled this way, where they went.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(Land)
                            .among(Objects::named("milled")),
                    ),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, target opponent mills three cards, then you draw a card for each land card put into their graveyard this way."),
    )
}
