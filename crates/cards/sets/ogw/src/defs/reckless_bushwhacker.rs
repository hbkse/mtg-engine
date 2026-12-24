use crate::helpers::*;
use crate::ids::RECKLESS_BUSHWHACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Reckless Bushwhacker: Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Haste
// When this creature enters, if its surge cost was paid, other creatures you control get +1/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECKLESS_BUSHWHACKER, "Reckless Bushwhacker", "{2}{R}", &["Goblin", "Warrior", "Ally"], 2, 1)
        .with_ability(Ability::surge("{1}{R}"))
        .with_keywords(&[Keyword::Haste])
        // Rules 603.4 / 400.7d: read on the permanent the spell became.
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::surge_cost_paid(),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control().other()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control().other()),
                        Keyword::Haste,
                    ),
                ]),
            )
            .with_text("When this creature enters, if its surge cost was paid, other creatures you control get +1/+0 and gain haste until end of turn."),
        )
}
