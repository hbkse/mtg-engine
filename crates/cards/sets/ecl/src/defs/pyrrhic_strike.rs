use crate::helpers::*;
use crate::ids::PYRRHIC_STRIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyrrhic Strike: As an additional cost to cast this spell, you may blight 2. (You may put two -1/-1 counters on a creature you control.)
// Choose one. If this spell's additional cost was paid, choose both instead.
// • Destroy target artifact or enchantment.
// • Destroy target creature with mana value 3 or greater.
pub fn card() -> CardDefinition {
    let mut c = CardDefinition::instant(PYRRHIC_STRIKE, "Pyrrhic Strike", "{2}{W}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::blight(2)))
        .modal(vec![
            (
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().min_mana_value(3),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ]);
    // Rule 700.2d: "If this spell's additional cost was paid, choose both
    // instead."
    if let Some(Ability::Spell(spell)) = c.abilities.last_mut() {
        spell.choose_more_if = Some((Condition::AdditionalCostPaid, 2));
    }
    c
}
