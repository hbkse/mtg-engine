use crate::ids::BATTLE_RAMPART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Battle Rampart: Defender
// {T}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLE_RAMPART, "Battle Rampart", "{2}{R}", &["Wall"], 1, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            )
            .with_text("{T}: Target creature gains haste until end of turn."),
        )
}
