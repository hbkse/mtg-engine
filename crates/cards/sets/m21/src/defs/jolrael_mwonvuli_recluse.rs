use crate::helpers::*;
use crate::ids::JOLRAEL_MWONVULI_RECLUSE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jolrael, Mwonvuli Recluse: Whenever you draw your second card each turn, create a 2/2 green Cat creature token.
// {4}{G}{G}: Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is fixed as the ability resolves.
    let x = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::creature(
        JOLRAEL_MWONVULI_RECLUSE,
        "Jolrael, Mwonvuli Recluse",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("m21", token_ids::CAT_2_2_GREEN), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 2/2 green Cat creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{G}")],
            vec![],
            Effect::set_base_power_toughness(Objects::Matching(creatures_you_control()), x(), x(), true),
        )
        .with_text("{4}{G}{G}: Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards in your hand."),
    )
}
