use crate::helpers::*;
use crate::ids::LORD_OF_THE_NAZGUL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lord of the Nazgûl: Flying
// Wraiths you control have protection from Ring-bearers.
// Whenever you cast an instant or sorcery spell, create a 3/3 black Wraith creature token with menace. Then if you control nine or more Wraiths, Wraiths you control have base power and toughness 9/9 until end of turn.
pub fn card() -> CardDefinition {
    let wraiths = || ObjectFilter::permanent().subtype("Wraith").you_control();
    CardDefinition::creature(
        LORD_OF_THE_NAZGUL,
        "Lord of the Nazgûl",
        "{3}{U}{B}",
        &["Wraith", "Noble"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rules 702.16a / 701.54e: from anyone's Ring-bearer.
    .with_ability(have(
        wraiths(),
        Ability::ProtectionFrom(ObjectFilter::permanent().ring_bearer(true)),
    ))
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("ltc", token_ids::WRAITH), 1),
                Effect::when(
                    control_at_least(wraiths(), 9),
                    Effect::set_base_power_toughness(
                        Objects::Matching(wraiths()),
                        Amount::Fixed(9),
                        Amount::Fixed(9),
                        true,
                    ),
                ),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, create a 3/3 black Wraith creature token with menace. Then if you control nine or more Wraiths, Wraiths you control have base power and toughness 9/9 until end of turn."),
    )
}
