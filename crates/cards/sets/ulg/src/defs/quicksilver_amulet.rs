use crate::helpers::*;
use crate::ids::QUICKSILVER_AMULET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Quicksilver Amulet: {4}, {T}: You may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(QUICKSILVER_AMULET, "Quicksilver Amulet", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{4}, {T}: You may put a creature card from your hand onto the battlefield."),
    )
}
