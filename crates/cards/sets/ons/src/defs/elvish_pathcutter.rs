use crate::helpers::*;
use crate::ids::ELVISH_PATHCUTTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Pathcutter: {2}{G}: Target Elf creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_PATHCUTTER,
        "Elvish Pathcutter",
        "{3}{G}",
        &["Elf", "Scout"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(creatures_of_type("Elf"))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Forestwalk),
        )
        .with_text("{2}{G}: Target Elf creature gains forestwalk until end of turn."),
    )
}
