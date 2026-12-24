use crate::helpers::*;
use crate::ids::ARCTIC_AVEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arctic Aven: Flying
// This creature gets +1/+1 as long as you control a Plains.
// {W}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCTIC_AVEN,
        "Arctic Aven",
        "{2}{U}",
        &["Bird", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Plains"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("{W}: This creature gains lifelink until end of turn."),
    )
}
