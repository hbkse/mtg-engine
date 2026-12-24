use crate::helpers::*;
use crate::ids::INQUISITOR_GREYFAX;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inquisitor Greyfax: Vigilance
// Unquestionable Wisdom — Other creatures you control get +1/+0 and have vigilance.
// Hunt for Heresy — {1}, {T}: Tap target creature an opponent controls. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(INQUISITOR_GREYFAX, "Inquisitor Greyfax", "{1}{W}{U}{B}", &["Human", "Inquisitor"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::anthem(creatures_you_control().other(), 1, 0))
        .with_ability(Ability::grant(creatures_you_control().other(), Keyword::Vigilance))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::investigate()]),
            )
            .with_text("Hunt for Heresy — {1}, {T}: Tap target creature an opponent controls. Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
}
