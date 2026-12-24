use crate::ids::GROTESQUE_MUTATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Grotesque Mutation: Target creature gets +3/+1 and gains lifelink until end of turn. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GROTESQUE_MUTATION, "Grotesque Mutation", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        ]),
    )
}
