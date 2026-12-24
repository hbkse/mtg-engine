use crate::helpers::*;
use crate::ids::PORT_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Port Town: As this land enters, you may reveal a Plains or Island card from your hand. If you don't, this land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    snarl(
        PORT_TOWN,
        "Port Town",
        ["Plains", "Island"],
        [ManaType::White, ManaType::Blue],
    )
}
