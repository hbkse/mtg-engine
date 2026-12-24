use crate::helpers::*;
use crate::ids::CRYOTHEORY_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Cryotheory Adept: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.) {3}{U}, Exile this card from your graveyard: Tap target creature and put a stun counter on it. Activate only as a sorcery. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYOTHEORY_ADEPT,
        "Cryotheory Adept",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        from_graveyard(
            vec![mana("{3}{U}"), Cost::ExileThis],
            vec![TargetSpec::creature()],
            tap_and_stun(Objects::Target(0)),
            true,
        )
        .with_text("{3}{U}, Exile this card from your graveyard: Tap target creature and put a stun counter on it. Activate only as a sorcery."),
    )
}
