use crate::helpers::*;
use crate::ids::THE_GOLD_SAUCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// The Gold Saucer: {T}: Add {C}.
// {2}, {T}: Flip a coin. If you win the flip, create a Treasure token.
// {3}, {T}, Sacrifice two artifacts: Draw a card.
pub fn card() -> CardDefinition {
    let artifact =
        || Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact).you_control());
    CardDefinition::land(THE_GOLD_SAUCER, "The Gold Saucer")
        .with_subtypes(&["Town"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::flip_coin(
                    Some(Effect::create_tokens(token("fin", token_ids::TREASURE), 1)),
                    None,
                ),
            )
            .with_text("{2}, {T}: Flip a coin. If you win the flip, create a Treasure token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, artifact(), artifact()],
                vec![],
                Effect::draw(1),
            )
            .with_text("{3}, {T}, Sacrifice two artifacts: Draw a card."),
        )
}
