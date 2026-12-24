use crate::helpers::*;
use crate::ids::TOWER_OF_CHAMPIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tower of Champions: {8}, {T}: Target creature gets +6/+6 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_CHAMPIONS, "Tower of Champions", "{4}").with_ability(
        Ability::activated(
            vec![mana("{8}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 6, 6),
        )
        .with_text("{8}, {T}: Target creature gets +6/+6 until end of turn."),
    )
}
