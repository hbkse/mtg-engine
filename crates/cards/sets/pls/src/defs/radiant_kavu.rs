use crate::helpers::*;
use crate::ids::RADIANT_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Radiant Kavu: {R}{G}{W}: Prevent all combat damage blue creatures and black creatures would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RADIANT_KAVU, "Radiant Kavu", "{R}{G}{W}", &["Kavu"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{R}{G}{W}")],
            vec![],
            // Rules 615.9 / 611.2c: judged as each creature would deal the
            // damage.
            DamageShield {
                any_recipient: true,
                ..DamageShield::to(DamageTo::Several(vec![]))
            }
            .combat()
            .from_sources(ObjectFilter::creature().color(Color::Blue).color(Color::Black))
            .effect(),
        )
        .with_text("{R}{G}{W}: Prevent all combat damage blue creatures and black creatures would deal this turn."),
    )
}
