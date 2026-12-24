use crate::helpers::*;
use crate::ids::POWER_PACK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Power Pack: Flying, vigilance, trample, haste
// Whenever Power Pack deals combat damage to a player, exile target instant or sorcery card from your graveyard chosen at random. At the beginning of your next upkeep, you may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POWER_PACK,
        "Power Pack",
        "{1}{R}{G}{W}{U}",
        &["Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Trample,
        Keyword::Haste,
    ])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // Rule 115.1: the target is chosen at random as the ability is
            // put on the stack.
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).at_random()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7: your next upkeep, once.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::may_cast(Objects::named("exiled"), true).exiled_instead_of_graveyard(),
                ),
            ]),
        )
        .with_text("Whenever Power Pack deals combat damage to a player, exile target instant or sorcery card from your graveyard chosen at random. At the beginning of your next upkeep, you may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
    )
}
