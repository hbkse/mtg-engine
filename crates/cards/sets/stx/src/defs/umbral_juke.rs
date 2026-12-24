use crate::helpers::*;
use crate::ids::UMBRAL_JUKE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Umbral Juke: Choose one —
// • Target player sacrifices a creature or planeswalker of their choice.
// • Create a 2/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UMBRAL_JUKE, "Umbral Juke", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().with_type(CardType::Planeswalker),
                count: Amount::Fixed(1),
            },
        ),
        (
            vec![],
            Effect::create_tokens(token("stx", token_ids::INKLING_2_1_WHITE_BLACK), 1),
        ),
    ])
}
