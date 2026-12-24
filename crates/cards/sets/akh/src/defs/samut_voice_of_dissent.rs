use crate::helpers::*;
use crate::ids::SAMUT_VOICE_OF_DISSENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Samut, Voice of Dissent: Flash
// Double strike, vigilance, haste
// Other creatures you control have haste.
// {W}, {T}: Untap another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMUT_VOICE_OF_DISSENT,
        "Samut, Voice of Dissent",
        "{3}{R}{G}",
        &["Human", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flash,
        Keyword::DoubleStrike,
        Keyword::Vigilance,
        Keyword::Haste,
    ])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Untap another target creature."),
    )
}
