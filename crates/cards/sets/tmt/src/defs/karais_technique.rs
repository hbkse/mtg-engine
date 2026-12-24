use crate::ids::KARAIS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Karai's Technique: Sneak {W}{B} (You may cast this spell for {W}{B} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Choose one or both —
// • Target creature gets +3/+3 until end of turn.
// • Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KARAIS_TECHNIQUE, "Karai's Technique", "{1}{W}{B}")
        .with_ability(Ability::sneak("{W}{B}"))
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 3, 3)),
                (vec![TargetSpec::creature()], Effect::pump(0, -3, -3)),
            ],
        )
        .choosing_at_least(1)
}
