use crate::ids::RADIATE;
use mtg_engine_core::card::CardDefinition;

// Radiate: Choose target instant or sorcery spell that targets only a single permanent or player. Copy that spell for each other permanent or player the spell could target. Each copy targets a different one of those permanents and players.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADIATE, "Radiate", "{3}{R}{R}").spell(
        vec![mtg_engine_core::target::TargetSpec::object(
            mtg_engine_core::target::ObjectFilter::spell()
                .any_type(&[
                    mtg_engine_core::card::CardType::Instant,
                    mtg_engine_core::card::CardType::Sorcery,
                ])
                .single_target(),
        )],
        mtg_engine_core::effect::Effect::copy_spell_for_each_other_target(0),
    )
}
