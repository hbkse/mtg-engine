use crate::helpers::*;
use crate::ids::TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Tovolar's Huntmaster: When this creature enters, create two 2/2 green Wolf creature tokens.
// Daybound
// // Tovolar's Packleader: Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens.
// {2}{G}{G}: Another target Wolf or Werewolf you control fights target creature you don't control.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER, "Tovolar's Huntmaster", "{4}{G}{G}", &["Human", "Werewolf"], 6, 6)
    .with_ability(Ability::when_enters(Effect::create_tokens(token("mid", token_ids::WOLF_2_2_GREEN), 2)).with_text("When this creature enters, create two 2/2 green Wolf creature tokens."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER, "Tovolar's Packleader", "", &["Werewolf"], 7, 7)
        .with_color_indicator(&[Color::Green])
        .with_ability(Ability::triggered(
        Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
        vec![],
        Effect::create_tokens(token("mid", token_ids::WOLF_2_2_GREEN), 2),
    )
    .with_text("Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens."))
        .with_ability(Ability::activated(vec![mana("{2}{G}{G}")], vec![TargetSpec::object(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])).other()), TargetSpec::object(opponents_creature())], Effect::Fight { a: Objects::Target(0), b: Objects::Target(1) }).with_text("{2}{G}{G}: Another target Wolf or Werewolf you control fights target creature you don't control."))
        .with_ability(Ability::nightbound()),
    )
}
