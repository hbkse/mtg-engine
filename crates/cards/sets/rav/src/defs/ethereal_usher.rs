use crate::helpers::*;
use crate::ids::ETHEREAL_USHER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ethereal Usher: {U}, {T}: Target creature can't be blocked this turn.
// Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHEREAL_USHER,
        "Ethereal Usher",
        "{5}{U}",
        &["Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{U}, {T}: Target creature can't be blocked this turn."),
    )
    .with_ability(Ability::transmute("{1}{U}{U}"))
}
