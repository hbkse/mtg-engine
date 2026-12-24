use crate::helpers::*;
use crate::ids::SUNHOME_FORTRESS_OF_THE_LEGION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Sunhome, Fortress of the Legion: {T}: Add {C}.
// {2}{R}{W}, {T}: Target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(
        SUNHOME_FORTRESS_OF_THE_LEGION,
        "Sunhome, Fortress of the Legion",
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("{2}{R}{W}, {T}: Target creature gains double strike until end of turn."),
    )
}
