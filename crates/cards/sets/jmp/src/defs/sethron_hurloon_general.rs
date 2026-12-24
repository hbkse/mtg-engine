use crate::helpers::*;
use crate::ids::SETHRON_HURLOON_GENERAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sethron, Hurloon General: Whenever Sethron or another nontoken Minotaur you control enters, create a 2/3 red Minotaur creature token.
// {2}{B/R}: Minotaurs you control get +1/+0 and gain menace and haste until end of turn. ({B/R} can be paid with either {B} or {R}.)
pub fn card() -> CardDefinition {
    let your_minotaurs =
        || Objects::Matching(ObjectFilter::permanent().subtype("Minotaur").you_control());
    CardDefinition::creature(SETHRON_HURLOON_GENERAL, "Sethron, Hurloon General", "{3}{R}{R}", &["Minotaur", "Warrior"], 4, 4)
        .legendary()
        .with_ability(
            // "Nontoken" qualifies only the other Minotaurs.
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .subtype("Minotaur")
                        .token(false)
                        .other(),
                ])),
                vec![],
                Effect::create_tokens(token("jmp", token_ids::MINOTAUR), 1),
            )
            .with_text("Whenever Sethron or another nontoken Minotaur you control enters, create a 2/3 red Minotaur creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B/R}")],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: your_minotaurs(),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(your_minotaurs(), Keyword::Menace),
                    Effect::gain_keyword(your_minotaurs(), Keyword::Haste),
                ]),
            )
            .with_text("{2}{B/R}: Minotaurs you control get +1/+0 and gain menace and haste until end of turn. ({B/R} can be paid with either {B} or {R}.)"),
        )
}
