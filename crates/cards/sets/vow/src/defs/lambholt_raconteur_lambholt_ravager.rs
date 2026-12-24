use crate::helpers::*;
use crate::ids::LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Lambholt Raconteur: Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
// Daybound
// // Lambholt Ravager: Whenever you cast a noncreature spell, this creature deals 2 damage to each opponent.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER, "Lambholt Raconteur", "{3}{R}", &["Human", "Werewolf"], 2, 4)
    .with_ability(Ability::triggered(
        Trigger::casts(Who::You, noncreature_spell()),
        vec![],
        damage_each_opponent(1),
    )
    .with_text("Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(LAMBHOLT_RACONTEUR_LAMBHOLT_RAVAGER, "Lambholt Ravager", "", &["Werewolf"], 4, 4)
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::triggered(
        Trigger::casts(Who::You, noncreature_spell()),
        vec![],
        damage_each_opponent(2),
    )
    .with_text("Whenever you cast a noncreature spell, this creature deals 2 damage to each opponent."))
        .with_ability(Ability::nightbound())
    )
}
