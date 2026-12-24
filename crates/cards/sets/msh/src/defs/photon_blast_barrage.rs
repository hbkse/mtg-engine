use crate::ids::PHOTON_BLAST_BARRAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Photon Blast Barrage: When you cast this spell, copy it X times. You may choose new targets for the copies.
// Photon Blast Barrage deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHOTON_BLAST_BARRAGE, "Photon Blast Barrage", "{X}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::copy_spell(Objects::Triggering).times(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ValueOfX,
                    }),
            )
            .with_text("When you cast this spell, copy it X times. You may choose new targets for the copies."),
        )
        .spell(vec![TargetSpec::creature()], Effect::damage(1, 0))
}
