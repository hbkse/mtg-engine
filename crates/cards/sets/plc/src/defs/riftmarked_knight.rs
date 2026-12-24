use crate::helpers::*;
use crate::ids::RIFTMARKED_KNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Riftmarked Knight: Protection from black; flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Suspend 3—{1}{W}{W}
// When the last time counter is removed from this card while it's exiled, create a 2/2 black Knight creature token with flanking, protection from white, and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIFTMARKED_KNIGHT,
        "Riftmarked Knight",
        "{1}{W}{W}",
        &["Human", "Rebel", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::flanking())
    .suspend(3, "{1}{W}{W}")
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::counters_removed(
                ObjectFilter::card_in_exile().this(),
                CounterKind::time(),
                true,
            ),
            None,
            vec![],
            Effect::create_tokens(token("plc", token_ids::KNIGHT_2_2_BLACK), 1),
        )
        .with_text("When the last time counter is removed from this card while it's exiled, create a 2/2 black Knight creature token with flanking, protection from white, and haste."),
    )
}
