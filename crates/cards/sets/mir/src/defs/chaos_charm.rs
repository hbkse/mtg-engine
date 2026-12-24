use crate::ids::CHAOS_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chaos Charm: Choose one —
// • Destroy target Wall.
// • Chaos Charm deals 1 damage to target creature.
// • Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAOS_CHARM, "Chaos Charm", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![TargetSpec::creature()], Effect::damage(1, 0)),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ),
    ])
}
