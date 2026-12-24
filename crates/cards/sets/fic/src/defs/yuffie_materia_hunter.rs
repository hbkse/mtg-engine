use crate::ids::YUFFIE_MATERIA_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yuffie, Materia Hunter: Ninjutsu {1}{R} ({1}{R}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// When Yuffie enters, gain control of target noncreature artifact for as long as you control Yuffie. Then you may attach an Equipment you control to Yuffie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUFFIE_MATERIA_HUNTER,
        "Yuffie, Materia Hunter",
        "{2}{R}",
        &["Human", "Ninja"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::ninjutsu("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature),
            )],
            Effect::seq(vec![
                // Rule 611.2b: nothing if you no longer control Yuffie.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
                // The artifact just gained too, if it's an Equipment.
                Effect::when(
                    Condition::this_on_battlefield(),
                    Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::Attach {
                            what: Objects::named("chosen"),
                            to: Objects::This,
                        },
                    ]),
                ),
            ]),
        )
        .with_text("When Yuffie enters, gain control of target noncreature artifact for as long as you control Yuffie. Then you may attach an Equipment you control to Yuffie."),
    )
}
