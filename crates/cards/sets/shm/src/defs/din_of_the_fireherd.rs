use crate::helpers::*;
use crate::ids::DIN_OF_THE_FIREHERD;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Din of the Fireherd: Create a 5/5 black and red Elemental creature token. Target opponent sacrifices a creature of their choice for each black creature you control, then sacrifices a land of their choice for each red creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DIN_OF_THE_FIREHERD,
        "Din of the Fireherd",
        "{5}{B/R}{B/R}{B/R}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::create_tokens(token("shm", token_ids::ELEMENTAL_5_5_BLACK_RED), 1),
            // Each count is read as its own instruction is performed (608.2c),
            // with the token already on the battlefield.
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: count(creatures_you_control().color(Color::Black)),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: count(creatures_you_control().color(Color::Red)),
            },
        ]),
    )
}
