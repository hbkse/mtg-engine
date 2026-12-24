use crate::helpers::*;
use crate::ids::CONSTRICTOR_SAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Constrictor Sage: When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Renew — {2}{U}, Exile this card from your graveyard: Tap target creature an opponent controls and put a stun counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSTRICTOR_SAGE,
        "Constrictor Sage",
        "{4}{U}",
        &["Snake", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
    )
    .with_ability(renew(
        "{2}{U}",
        vec![TargetSpec::object(opponents_creature())],
        tap_and_stun(Objects::Target(0)),
        "Renew — {2}{U}, Exile this card from your graveyard: Tap target creature an opponent controls and put a stun counter on it. Activate only as a sorcery.",
    ))
}
