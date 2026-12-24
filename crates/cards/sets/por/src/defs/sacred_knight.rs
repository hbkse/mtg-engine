use crate::ids::SACRED_KNIGHT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sacred Knight: This creature can't be blocked by black and/or red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SACRED_KNIGHT,
        "Sacred Knight",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .color(Color::Black)
                .color(Color::Red),
        ),
    }))
}
