use crate::helpers::*;
use crate::ids::CRIMSON_COWL_MASTER_OF_EVIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ControllerFilter;

// Crimson Cowl, Master of Evil: Whenever one or more nontoken Villains you control attack a player, you create a 2/1 black Villain creature token with menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_COWL_MASTER_OF_EVIL,
        "Crimson Cowl, Master of Evil",
        "{2}{B}",
        &["Human", "Villain"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(
                    creatures_you_control()
                        .subtype("Villain")
                        .token(false)
                        .attacking_player(ControllerFilter::Any),
                ),
            ),
            vec![],
            Effect::create_tokens(token("msc", token_ids::VILLAIN), 1),
        )
        .with_text("Whenever one or more nontoken Villains you control attack a player, you create a 2/1 black Villain creature token with menace."),
    )
}
