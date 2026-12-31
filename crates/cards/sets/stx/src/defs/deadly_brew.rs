use crate::helpers::*;
use crate::ids::DEADLY_BREW;
use mtg_engine_core::card::{CardDefinition, CardType, CardType::*};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Deadly Brew: Each player sacrifices a creature or planeswalker of their choice. If you sacrificed a permanent this way, you may return another permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADLY_BREW, "Deadly Brew", "{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().any_type(&[Creature, Planeswalker]),
                count: mtg_engine_core::effect::Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::YouSacrificedThisWay,
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: permanent_card_in_your_graveyard()
                        .other_than(Objects::named("sacrificed")),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ]),
    )
}

fn permanent_card_in_your_graveyard() -> ObjectFilter {
    ObjectFilter::card_in_graveyard()
        .you_control()
        .any_type(&CardType::PERMANENT_TYPES)
}
