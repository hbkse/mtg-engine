use crate::helpers::*;
use crate::ids::ELECTRIC_EEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Electric Eel: When this creature enters, it deals 1 damage to you.
// {R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELECTRIC_EEL, "Electric Eel", "{U}", &["Fish"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::damage(1, PlayerRef::Controller),
            )
            .with_text("When this creature enters, it deals 1 damage to you."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R}{R}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::damage(1, PlayerRef::Controller),
                ]),
            )
            .with_text(
                "{R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you.",
            ),
        )
}
