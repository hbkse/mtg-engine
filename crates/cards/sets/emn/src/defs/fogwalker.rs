use crate::ids::FOGWALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Fogwalker: Skulk (This creature can't be blocked by creatures with greater power.)
// When this creature enters, target creature an opponent controls doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOGWALKER, "Fogwalker", "{1}{U}", &["Spirit"], 1, 3)
        .with_ability(Ability::skulk())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            )
            .with_text("When this creature enters, target creature an opponent controls doesn't untap during its controller's next untap step."),
        )
}
