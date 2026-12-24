use crate::helpers::*;
use crate::ids::DROWN_IN_FILTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drown in Filth: Choose target creature. Mill four cards, then that creature gets -1/-1 until end of turn for each land card in your graveyard.
pub fn card() -> CardDefinition {
    let lands = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Land)
                    .you_own(),
            )),
            -1,
        )
    };
    CardDefinition::sorcery(DROWN_IN_FILTH, "Drown in Filth", "{B}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            },
            Effect::Pump {
                what: Objects::Target(0),
                power: lands(),
                toughness: lands(),
            },
        ]),
    )
}
