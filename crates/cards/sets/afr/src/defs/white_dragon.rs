use crate::helpers::*;
use crate::ids::WHITE_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// White Dragon: Flying
// Cold Breath — When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHITE_DRAGON, "White Dragon", "{4}{W}{W}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(opponents_creature())],
        Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None)]),
    )
    .with_text("Cold Breath — When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step."))
}
