use crate::ids::LORD_OF_SHATTERSKULL_PASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lord of Shatterskull Pass: Level up {1}{R} ({1}{R}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-5
// 6/6
// LEVEL 6+
// 6/6
// Whenever this creature attacks, it deals 6 damage to each creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_OF_SHATTERSKULL_PASS,
        "Lord of Shatterskull Pass",
        "{3}{R}",
        &["Minotaur", "Shaman"],
        3,
        3,
    )
    .with_ability(Ability::level_up("{1}{R}"))
    .level_band(1, Some(5), 6, 6, vec![])
    .level_band(
        6,
        None,
        6,
        6,
        vec![Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                ),
                amount: Amount::Fixed(6),
            },
        )
        .with_text("Whenever this creature attacks, it deals 6 damage to each creature defending player controls.")],
    )
}
