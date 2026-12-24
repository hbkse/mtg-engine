use crate::helpers::*;
use crate::ids::LATHLISS_DRAGON_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Lathliss, Dragon Queen: Flying. Whenever another nontoken Dragon you control enters, create a 5/5 red Dragon creature token with flying. {1}{R}: Dragons you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATHLISS_DRAGON_QUEEN,
        "Lathliss, Dragon Queen",
        "{4}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::enters(
            ObjectFilter::permanent()
                .subtype("Dragon")
                .you_control()
                .token(false)
                .other(),
        ),
        vec![],
        Effect::create_tokens(token("fdn", token_ids::DRAGON_5_5_RED), 1),
    ).with_text("Whenever another nontoken Dragon you control enters, create a 5/5 red Dragon creature token with flying."))
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{1}{R}").unwrap())],
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::permanent().subtype("Dragon").you_control()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ).with_text("{1}{R}: Dragons you control get +1/+0 until end of turn."))
}
