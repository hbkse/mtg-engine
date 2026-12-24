use crate::helpers::*;
use crate::ids::RESOLUTE_SURVIVORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// You may exert this creature as it attacks. (It won't untap during your next untap step.)
// Whenever you exert a creature, this creature deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_SURVIVORS,
        "Resolute Survivors",
        "{1}{R}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::exert_as_it_attacks())
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![],
            Effect::seq(vec![each_opponent_damage(1), Effect::gain_life(1)]),
        )
        .with_text("Whenever you exert a creature, this creature deals 1 damage to each opponent and you gain 1 life."),
    )
}
