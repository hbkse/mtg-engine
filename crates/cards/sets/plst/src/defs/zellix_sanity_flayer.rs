use crate::helpers::*;
use crate::ids::ZELLIX_SANITY_FLAYER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Zellix, Sanity Flayer: Hive Mind — Whenever a player mills one or more creature cards, you create a 1/1 black Horror creature token.
// {1}, {T}: Target player mills three cards.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZELLIX_SANITY_FLAYER, "Zellix, Sanity Flayer", "{2}{U}", &["Horror"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::mills_one_or_more(
                    Who::Any,
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                )),
                vec![],
                Effect::create_tokens(token("clb", token_ids::HORROR_1_1_BLACK), 1),
            )
            .with_text("Hive Mind — Whenever a player mills one or more creature cards, you create a 1/1 black Horror creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{1}")), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("{1}, {T}: Target player mills three cards."),
        )
        .with_keywords(&[Keyword::ChooseABackground])
}
