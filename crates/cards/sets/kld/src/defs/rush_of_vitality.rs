use crate::ids::RUSH_OF_VITALITY;
use mtg_engine_core::ability::Keyword::{Indestructible, Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rush of Vitality: Target creature gets +1/+0 and gains lifelink and indestructible until end of turn. (Damage dealt by that creature also causes its controller to gain that much life, and it can't be destroyed by damage or effects that say "destroy.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSH_OF_VITALITY, "Rush of Vitality", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Lifelink),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        ]),
    )
}
