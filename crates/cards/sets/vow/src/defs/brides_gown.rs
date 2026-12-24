use crate::helpers::*;
use crate::ids::BRIDES_GOWN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Bride's Gown: Equipped creature gets +2/+0. It gets an additional +0/+2 and has first strike as long as an Equipment named Groom's Finery is attached to a creature you control.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let finery = || {
        control_at_least(
            ObjectFilter::permanent()
                .named("Groom's Finery")
                .attached_to(creatures_you_control()),
            1,
        )
    };
    CardDefinition::equipment(BRIDES_GOWN, "Bride's Gown", "{1}{W}", "{2}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::as_long_as(
            finery(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ))
        .with_ability(Ability::as_long_as(
            finery(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
}
