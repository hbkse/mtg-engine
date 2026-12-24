use crate::ids::ARDENN_INTREPID_ARCHAEOLOGIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ardenn, Intrepid Archaeologist: At the beginning of combat on your turn, you may attach any number of Auras and Equipment you control to target permanent or player.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let chosen = || Objects::named("chosen");
    CardDefinition::creature(
        ARDENN_INTREPID_ARCHAEOLOGIST,
        "Ardenn, Intrepid Archaeologist",
        "{2}{W}",
        &["Kor", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::permanent_or_player()],
            Effect::seq(vec![
                // Rule 608.2d: chosen as the ability resolves; none is "may".
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .subtype("Aura")
                        .subtype("Equipment")
                        .you_control(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                // Rule 701.3a: whichever the target is; what can't be
                // attached to it stays where it is.
                Effect::Attach {
                    what: chosen(),
                    to: Objects::Target(0),
                },
                Effect::AttachToThatPlayer {
                    what: chosen(),
                    player: PlayerRef::Target(0),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, you may attach any number of Auras and Equipment you control to target permanent or player."),
    )
}
