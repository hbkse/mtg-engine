use crate::ids::SCARRED_PUMA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Scarred Puma: This creature can't attack unless a black or green creature also attacks.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCARRED_PUMA, "Scarred Puma", "{R}", &["Cat"], 2, 1).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackUnlessOthersAttack {
                at_least: 1,
                others: ObjectFilter::creature()
                    .color(Color::Black)
                    .color(Color::Green),
            },
        }),
    )
}
