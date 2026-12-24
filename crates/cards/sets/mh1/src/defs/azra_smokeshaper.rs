use crate::ids::AZRA_SMOKESHAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Azra Smokeshaper: Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// When this creature enters, target creature you control gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZRA_SMOKESHAPER,
        "Azra Smokeshaper",
        "{3}{B}",
        &["Azra", "Ninja"],
        3,
        3,
    )
    .with_ability(Ability::ninjutsu("{1}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("When this creature enters, target creature you control gains indestructible until end of turn."),
    )
}
