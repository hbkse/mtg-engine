use crate::ids::INTEGRITY_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Integrity // Intervention
// Integrity ({R/W}, Instant): Target creature gets +2/+2 until end of turn.
// Intervention ({2}{R}{W}, Instant): Intervention deals 3 damage to any target and you gain 3 life.
pub fn card() -> CardDefinition {
    let id = INTEGRITY_INTERVENTION;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Integrity", "{R/W}")
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
        CardDefinition::instant(id, "Intervention", "{2}{R}{W}").spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
        ),
    )
}
