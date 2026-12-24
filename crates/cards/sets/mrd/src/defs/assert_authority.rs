use crate::helpers::*;
use crate::ids::ASSERT_AUTHORITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Assert Authority: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSERT_AUTHORITY, "Assert Authority", "{5}{U}{U}")
        .with_ability(Ability::Affinity(artifact()))
        .spell(
            vec![TargetSpec::spell()],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        )
}
