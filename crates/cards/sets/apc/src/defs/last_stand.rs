use crate::helpers::*;
use crate::ids::LAST_STAND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Last Stand: Target opponent loses 2 life for each Swamp you control. Last Stand deals damage to target creature equal to the number of Mountains you control. Create a 1/1 green Saproling creature token for each Forest you control. You gain 2 life for each Plains you control. Draw a card for each Island you control, then discard that many cards.
pub fn card() -> CardDefinition {
    // "Swamps you control" are permanents of the land type (rule 205.3i).
    let lands = |t: &str| count(ObjectFilter::permanent().subtype(t).you_control());
    let twice = |a: Amount| Amount::Scaled(Box::new(a), 2);
    CardDefinition::sorcery(LAST_STAND, "Last Stand", "{W}{U}{B}{R}{G}").spell(
        vec![TargetSpec::opponent(), TargetSpec::creature()],
        // Rule 608.2c: in the order written, each count read as its turn comes.
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: twice(lands("Swamp")),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(1),
                amount: lands("Mountain"),
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("inv", token_ids::SAPROLING),
                lands("Forest"),
            ),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: twice(lands("Plains")),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: lands("Island"),
            },
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(lands("Island")),
            },
        ]),
    )
}
