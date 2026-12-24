use crate::helpers::*;
use crate::ids::FLINTHOOF_BOAR;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flinthoof Boar: This creature gets +1/+1 as long as you control a Mountain.
// {R}: This creature gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLINTHOOF_BOAR, "Flinthoof Boar", "{1}{G}", &["Boar"], 2, 2)
        .with_ability(self_static(
            you_control_one(ObjectFilter::permanent().you_control().subtype("Mountain")),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Haste),
            )
            .with_text("{R}: This creature gains haste until end of turn."),
        )
}
