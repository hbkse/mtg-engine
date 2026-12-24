use crate::helpers::*;
use crate::ids::AINOK_SURVIVALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ainok Survivalist: Megamorph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, destroy target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AINOK_SURVIVALIST, "Ainok Survivalist", "{1}{G}", &["Dog", "Shaman"], 2, 1)
    .with_ability(Ability::megamorph("{1}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, destroy target artifact or enchantment an opponent controls."),
    )
}
