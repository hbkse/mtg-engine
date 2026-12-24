use crate::helpers::*;
use crate::ids::SCION_OF_STYGIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scion of Stygia: Flash
// Cone of Cold — When this creature enters, choose target creature an opponent controls, then roll a d20.
// 1—9 | Tap that creature.
// 10—20 | Tap that creature. It doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_STYGIA,
        "Scion of Stygia",
        "{2}{U}",
        &["Tiefling", "Shaman"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::roll_die(
                20,
                vec![
                    (1, 9, Effect::Tap(Objects::Target(0))),
                    (
                        10,
                        20,
                        Effect::seq(vec![
                            Effect::Tap(Objects::Target(0)),
                            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                        ]),
                    ),
                ],
            ),
        )
        .with_text("Cone of Cold — When this creature enters, choose target creature an opponent controls, then roll a d20."),
    )
}
