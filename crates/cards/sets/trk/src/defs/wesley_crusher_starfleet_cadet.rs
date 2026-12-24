use crate::helpers::*;
use crate::ids::WESLEY_CRUSHER_STARFLEET_CADET;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wesley Crusher, Starfleet Cadet: Flash
// When Wesley Crusher enters, choose two —
// • Counter target noncreature spell unless its controller pays {2}.
// • Return target creature with mana value 2 or less to its owner's hand.
// • Target creature can't be blocked this turn.
// • Target player draws two cards, then discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WESLEY_CRUSHER_STARFLEET_CADET,
        "Wesley Crusher, Starfleet Cadet",
        "{2}{U}{U}",
        &["Human", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    vec![TargetSpec::object(noncreature_spell())],
                    // Rule 118.12: "unless its controller pays".
                    Effect::PayOrElse {
                        payer: PlayerRef::ControllerOfTarget(0),
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::counter(0))),
                    },
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().max_mana_value(2),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(2),
                        },
                        discard_for(2, PlayerRef::Target(0)),
                    ]),
                ),
            ],
        )
        .with_text("When Wesley Crusher enters, choose two —"),
    )
}
