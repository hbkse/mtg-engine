use crate::helpers::*;
use crate::ids::CHANDRA_FLAMECALLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chandra, Flamecaller: +1: Create two 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step.
// 0: Discard all the cards in your hand, then draw that many cards plus one.
// −X: Chandra deals X damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_FLAMECALLER,
        "Chandra, Flamecaller",
        "{4}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(
                    token("ogw", token_ids::ELEMENTAL_3_1_RED).with_keywords(&[Keyword::Haste]),
                    2,
                ).named("created"),
                // Rule 603.7c: the tokens the previous instruction made.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("+1: Create two 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                }.named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
                },
            ]),
        )
        .with_text("0: Discard all the cards in your hand, then draw that many cards plus one."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::X,
            },
        )
        .with_text("−X: Chandra deals X damage to each creature."),
    )
}
