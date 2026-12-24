use crate::helpers::*;
use crate::ids::HUNDRED_TALON_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Hundred-Talon Strike: Target creature gets +1/+0 and gains first strike until end of turn.
// Splice onto Arcane—Tap an untapped white creature you control. (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNDRED_TALON_STRIKE, "Hundred-Talon Strike", "{W}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane_with(vec![Cost::tap_matching(
            creatures_you_control().color(Color::White).tapped(false),
            1,
        )]))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
}
