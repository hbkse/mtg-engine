use crate::helpers::*;
use crate::ids::BLOODRITE_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodrite Invoker: {8}: Target player loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODRITE_INVOKER,
        "Bloodrite Invoker",
        "{2}{B}",
        &["Vampire", "Shaman"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
        )
        .with_text("{8}: Target player loses 3 life and you gain 3 life."),
    )
}
