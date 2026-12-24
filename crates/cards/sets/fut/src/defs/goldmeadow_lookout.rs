use crate::helpers::*;
use crate::ids::GOLDMEADOW_LOOKOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Goldmeadow Lookout: {W}, {T}, Discard a card: Create a 1/1 white Kithkin Soldier creature token named Goldmeadow Harrier. It has "{W}, {T}: Tap target creature."
pub fn card() -> CardDefinition {
    // No Scryfall token set prints this Harrier: defined here.
    let harrier = CardDefinition::creature_token(
        "Goldmeadow Harrier",
        &[Color::White],
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    );
    CardDefinition::creature(
        GOLDMEADOW_LOOKOUT,
        "Goldmeadow Lookout",
        "{3}{W}",
        &["Kithkin", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(harrier, 1),
        )
        .with_text("{W}, {T}, Discard a card: Create a 1/1 white Kithkin Soldier creature token named Goldmeadow Harrier. It has \"{W}, {T}: Tap target creature.\""),
    )
}
