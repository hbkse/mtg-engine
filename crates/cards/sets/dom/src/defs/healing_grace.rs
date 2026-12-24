use crate::ids::HEALING_GRACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Healing Grace: Prevent the next 3 damage that would be dealt to any target this turn by a source of your choice. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEALING_GRACE, "Healing Grace", "{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(3))
                .from_chosen_source(ObjectFilter::permanent()),
            Effect::gain_life(3),
        ]),
    )
}
