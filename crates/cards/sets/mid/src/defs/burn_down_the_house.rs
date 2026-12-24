use crate::helpers::*;
use crate::ids::BURN_DOWN_THE_HOUSE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Burn Down the House: Choose one —
// • Burn Down the House deals 5 damage to each creature and each planeswalker.
// • Create three 1/1 red Devil creature tokens with "When this token dies, it deals 1 damage to any target." They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BURN_DOWN_THE_HOUSE, "Burn Down the House", "{3}{R}{R}").modal(vec![
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(creature_or_planeswalker()),
                amount: Amount::Fixed(5),
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mid", token_ids::DEVIL), 3).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            ]),
        ),
    ])
}
