use crate::helpers::*;
use crate::ids::BRUTAL_CATHAR_MOONRAGE_BRUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Brutal Cathar: Whenever this creature enters or transforms into Brutal Cathar, exile target creature an opponent controls until this creature leaves the battlefield.
// Daybound
// // Moonrage Brute: First strike
// Ward—Pay 3 life.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRUTAL_CATHAR_MOONRAGE_BRUTE, "Brutal Cathar", "{2}{W}", &["Human", "Soldier", "Werewolf"], 2, 2)
    .with_ability(Ability::triggered(
        Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
        vec![TargetSpec::object(opponents_creature())],
        Effect::Exile { what: Objects::Target(0), until_source_leaves: true },
    )
    .with_text("Whenever this creature enters or transforms into Brutal Cathar, exile target creature an opponent controls until this creature leaves the battlefield."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(BRUTAL_CATHAR_MOONRAGE_BRUTE, "Moonrage Brute", "", &["Werewolf"], 3, 3)
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::ward("", 3))
        .with_ability(Ability::nightbound()),
    )
}
