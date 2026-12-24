use crate::ids::SUSPEND_AGGRESSION;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Suspend Aggression: Exile target nonland permanent and the top card of your library. For each of those cards, its owner may play it until the end of their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUSPEND_AGGRESSION, "Suspend Aggression", "{1}{R}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land))],
        {
            let may_play = |owner: ControllerFilter, player: Option<PlayerRef>| Effect::MayPlay {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile()
                        .among(Objects::named("exiled"))
                        .owned_by(owner),
                ),
                choose: None,
                // "Their next turn": the permission's player's (rule 611.2a).
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    player,
                    ..Default::default()
                },
            };
            Effect::seq(vec![
                // Both at once, one instruction.
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                        ObjectFilter::card_in_library().top_of_library().you_own(),
                    ]),
                ))
                .named("exiled"),
                may_play(ControllerFilter::You, None),
                may_play(
                    ControllerFilter::Opponent,
                    Some(PlayerRef::OwnerOfTarget(0)),
                ),
            ])
        },
    )
}
