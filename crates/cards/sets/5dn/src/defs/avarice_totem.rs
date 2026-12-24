use crate::helpers::*;
use crate::ids::AVARICE_TOTEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Avarice Totem: {5}: Exchange control of this artifact and target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AVARICE_TOTEM, "Avarice Totem", "{1}").with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ExchangeControl {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("{5}: Exchange control of this artifact and target nonland permanent."),
    )
}
