use crate::ids::CHOICE_OF_DAMNATIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Choice of Damnations: Target opponent chooses a number. You may have that player lose that much life. If you don't, that player sacrifices all but that many permanents of their choice.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::permanent().controlled_by_target(0);
    CardDefinition::sorcery(CHOICE_OF_DAMNATIONS, "Choice of Damnations", "{5}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChooseNumber { min: 0, max: None }),
                },
                // Rule 608.2d: you choose which, whatever the number is.
                Effect::ChoiceOf(vec![
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::ChosenNumber,
                    }
                    .worded("That player loses that much life"),
                    Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Target(0),
                            filter: theirs(),
                            count: Amount::ChosenNumber,
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("kept"),
                        Effect::its_controller_sacrifices(Objects::Matching(
                            theirs().other_than(Objects::named("kept")),
                        )),
                    ])
                    .worded("That player sacrifices all but that many permanents of their choice"),
                ]),
            ]),
        )
}
