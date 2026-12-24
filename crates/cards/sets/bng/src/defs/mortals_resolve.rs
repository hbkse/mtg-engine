use crate::ids::MORTALS_RESOLVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mortal's Resolve: Target creature gets +1/+1 and gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MORTALS_RESOLVE, "Mortal's Resolve", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
