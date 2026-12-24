use crate::helpers::*;
use crate::ids::ELVISH_WARMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Elvish Warmaster: Whenever one or more other Elves you control enter, create a 1/1 green Elf Warrior creature token. This ability triggers only once each turn.
// {5}{G}{G}: Elves you control get +2/+2 and gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let elves = || ObjectFilter::permanent().you_control().subtype("Elf");
    CardDefinition::creature(
        ELVISH_WARMASTER,
        "Elvish Warmaster",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().subtype("Elf").you_control().other(),
            )),
            vec![],
            Effect::create_tokens(token("khm", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
        )
        .with_text("Whenever one or more other Elves you control enter, create a 1/1 green Elf Warrior creature token. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(elves()),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(Objects::Matching(elves()), Deathtouch),
            ]),
        )
        .with_text("{5}{G}{G}: Elves you control get +2/+2 and gain deathtouch until end of turn."),
    )
}
