use crate::helpers::*;
use crate::ids::DRAGON_TURTLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragon Turtle: Flash
// Drag Below — When this creature enters, tap it and up to one target creature an opponent controls. They don't untap during their controllers' next untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGON_TURTLE, "Dragon Turtle", "{1}{U}{U}", &["Dragon", "Turtle"], 3, 5)
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(opponents_creature()).optional()],
        Effect::seq(vec![
            Effect::Tap(Objects::This),
            Effect::Tap(Objects::Target(0)),
            Effect::doesnt_untap_during_next_untap_step(Objects::This, None),
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        ]),
    )
    .with_text("Drag Below — When this creature enters, tap it and up to one target creature an opponent controls. They don't untap during their controllers' next untap steps."))
}
