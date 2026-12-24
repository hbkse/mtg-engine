use crate::ids::WILDHEART_INVOKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Wildheart Invoker: {8}: Target creature gets +5/+5 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDHEART_INVOKER,
        "Wildheart Invoker",
        "{2}{G}{G}",
        &["Elf", "Shaman"],
        4,
        3,
    )
    .with_ability(Ability::activated(
        vec![Cost::Mana(ManaCost::parse("{8}").unwrap())],
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 5, 5),
            Effect::gain_keyword(Objects::Target(0), Trample),
        ]),
    ).with_text("{8}: Target creature gets +5/+5 and gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)"))
}
