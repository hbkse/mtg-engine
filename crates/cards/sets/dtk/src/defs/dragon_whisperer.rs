use crate::helpers::*;
use crate::ids::DRAGON_WHISPERER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dragon Whisperer: {R}: This creature gains flying until end of turn.
// {1}{R}: This creature gets +1/+0 until end of turn.
// Formidable — {4}{R}{R}: Create a 4/4 red Dragon creature token with flying. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGON_WHISPERER, "Dragon Whisperer", "{R}{R}", &["Human", "Shaman"], 2, 2)
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::gain_keyword(Objects::This, Keyword::Flying))
            .with_text("{R}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::Pump { what: Objects::This, power: Amount::Fixed(1), toughness: Amount::Fixed(0) },
        )
        .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(
                vec![mana("{4}{R}{R}")],
                vec![],
                Effect::create_tokens(token("dtk", token_ids::DRAGON_4_4_RED_FLYING), 1),
            )
        })
        .with_text("Formidable — {4}{R}{R}: Create a 4/4 red Dragon creature token with flying. Activate only if creatures you control have total power 8 or greater."),
    )
}
