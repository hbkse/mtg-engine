use crate::ids::CANTANKEROUS_KEEPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cantankerous Keepers: Affinity for Elves (This spell costs {1} less to cast for each Elf you control.)
// When this creature enters, mill four cards, then put all Elf cards from among them into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANTANKEROUS_KEEPERS,
        "Cantankerous Keepers",
        "{5}{G}",
        &["Elf", "Soldier"],
        4,
        3,
    )
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Elf").you_control(),
    ))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }.named("milled"),
            Effect::ReturnToHand(Objects::Matching(
                // Rule 701.17c: wherever they went.
                ObjectFilter::in_zone(FilterZone::Any)
                    .subtype("Elf")
                    .among(Objects::named("milled")),
            )),
        ]))
        .with_text("When this creature enters, mill four cards, then put all Elf cards from among them into your hand."),
    )
}
