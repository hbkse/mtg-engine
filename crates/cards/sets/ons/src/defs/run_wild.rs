use crate::helpers::*;
use crate::ids::RUN_WILD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Run Wild: Until end of turn, target creature gains trample and "{G}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_WILD, "Run Wild", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                    .with_text("{G}: Regenerate this creature."),
            ),
        ]),
    )
}
