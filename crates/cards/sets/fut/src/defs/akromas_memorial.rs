use crate::helpers::*;
use crate::ids::AKROMAS_MEMORIAL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Akroma's Memorial: Creatures you control have flying, first strike, vigilance, trample, haste, and protection from black and from red.
pub fn card() -> CardDefinition {
    let protection = |color| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any).color(color),
            )),
        })
    };
    let mut card =
        CardDefinition::artifact(AKROMAS_MEMORIAL, "Akroma's Memorial", "{7}").legendary();
    for keyword in [Flying, FirstStrike, Vigilance, Trample, Haste] {
        card = card.with_ability(Ability::grant(creatures_you_control(), keyword));
    }
    card.with_ability(protection(Color::Black))
        .with_ability(protection(Color::Red))
}
