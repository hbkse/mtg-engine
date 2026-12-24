use crate::ids::CHOOSE_YOUR_WEAPON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Choose Your Weapon: Choose one —
// • Two-Weapon Fighting — Double target creature's power and toughness until end of turn.
// • Archery — This spell deals 5 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHOOSE_YOUR_WEAPON, "Choose Your Weapon", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::double_power_toughness(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::damage(5, 0),
        ),
    ])
}
