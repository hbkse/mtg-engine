use crate::ids::MASS_OF_MYSTERIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Mass of Mysteries: First strike, vigilance, trample
// At the beginning of combat on your turn, another target Elemental you control gains myriad until end of turn. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASS_OF_MYSTERIES,
        "Mass of Mysteries",
        "{W}{U}{B}{R}{G}",
        &["Elemental"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Elemental")
                    .you_control()
                    .other(),
            )],
            Effect::gain_ability(Objects::Target(0), Ability::myriad()),
        )
        .with_text("At the beginning of combat on your turn, another target Elemental you control gains myriad until end of turn."),
    )
}
