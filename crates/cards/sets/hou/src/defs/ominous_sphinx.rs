use crate::helpers::*;
use crate::ids::OMINOUS_SPHINX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ominous Sphinx: Flying
// Whenever you cycle or discard a card, target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OMINOUS_SPHINX, "Ominous Sphinx", "{3}{U}{U}", &["Sphinx"], 4, 4).with_keywords(&[Keyword::Flying]).with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -2, 0),
        )
        .with_text("Whenever you cycle or discard a card, target creature an opponent controls gets -2/-0 until end of turn."),
    )
}
