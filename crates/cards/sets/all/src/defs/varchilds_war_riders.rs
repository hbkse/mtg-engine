use crate::ids::VARCHILDS_WAR_RIDERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;

// Varchild's War-Riders: Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Trample; rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VARCHILDS_WAR_RIDERS,
        "Varchild's War-Riders",
        "{1}{R}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .with_ability(
        // No Scryfall token set prints this Survivor.
        Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::EachOpponent,
                    CardDefinition::creature_token("Survivor", &[Color::Red], &["Survivor"], 1, 1),
                    Amount::Fixed(1),
                )),
                payable: None,
            },
            "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token.",
        ),
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::rampage(1))
}
