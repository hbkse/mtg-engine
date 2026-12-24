use crate::helpers::*;
use crate::ids::HAVENGUL_SKAAB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Havengul Skaab: Whenever this creature attacks, return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVENGUL_SKAAB, "Havengul Skaab", "{5}{U}", &["Zombie", "Horror"], 4, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creatures_you_control().other(),
                        1,
                    ).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever this creature attacks, return another creature you control to its owner's hand."),
        )
}
