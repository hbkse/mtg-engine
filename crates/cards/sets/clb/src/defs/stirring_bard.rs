use crate::ids::STIRRING_BARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stirring Bard: Defender
// When this creature enters, you take the initiative.
// Mantle of Inspiration — {T}: Target creature gains menace and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STIRRING_BARD, "Stirring Bard", "{3}{R}", &["Dragon", "Bard"], 0, 4)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("Mantle of Inspiration — {T}: Target creature gains menace and haste until end of turn."),
    )
}
