use crate::helpers::*;
use crate::ids::OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Outland Liberator: {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// Daybound
// // Frenzied Trapbreaker: {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// Whenever this creature attacks, destroy target artifact or enchantment defending player controls.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER, "Outland Liberator", "{1}{G}", &["Human", "Werewolf"], 2, 2)
    .with_ability(Ability::activated(vec![mana("{1}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]))], Effect::Destroy(Objects::Target(0))).with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER, "Frenzied Trapbreaker", "", &["Werewolf"], 3, 3)
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::activated(vec![mana("{1}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]))], Effect::Destroy(Objects::Target(0))).with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."))
        .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]).opponent_controls())],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_text("Whenever this creature attacks, destroy target artifact or enchantment defending player controls."))
        .with_ability(Ability::nightbound()),
    )
}
