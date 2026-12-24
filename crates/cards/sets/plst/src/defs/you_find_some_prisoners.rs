use crate::ids::YOU_FIND_SOME_PRISONERS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// You Find Some Prisoners: Choose one —
// • Break Their Chains — Destroy target artifact.
// • Interrogate Them — Exile the top three cards of target opponent's library. Choose one of them. Until the end of your next turn, you may play that card, and you may spend mana as though it were mana of any color to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOU_FIND_SOME_PRISONERS, "You Find Some Prisoners", "{1}{R}").modal(
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(3)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: Some(1),
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            any_color: true,
                            ..Default::default()
                        },
                    },
                ]),
            ),
        ],
    )
}
