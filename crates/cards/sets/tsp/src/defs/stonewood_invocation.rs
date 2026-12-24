use crate::ids::STONEWOOD_INVOCATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stonewood Invocation: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Target creature gets +5/+5 and gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONEWOOD_INVOCATION, "Stonewood Invocation", "{3}{G}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 5, 5),
                Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
            ]),
        )
}
