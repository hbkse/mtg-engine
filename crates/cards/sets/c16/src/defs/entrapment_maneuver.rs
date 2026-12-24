use crate::helpers::*;
use crate::ids::ENTRAPMENT_MANEUVER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Entrapment Maneuver: Target player sacrifices an attacking creature of their choice. You create X 1/1 white Soldier creature tokens, where X is that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENTRAPMENT_MANEUVER, "Entrapment Maneuver", "{3}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().attacking(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // Ruling: its toughness as it last existed on the battlefield.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("c16", token_ids::SOLDIER_1_1_WHITE),
                Amount::Quantity {
                    of: Objects::named("sacrificed"),
                    what: Quantity::Toughness,
                },
            ),
        ]),
    )
}
