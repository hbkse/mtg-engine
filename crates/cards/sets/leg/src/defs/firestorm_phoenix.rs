use crate::ids::FIRESTORM_PHOENIX;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Firestorm Phoenix: Flying
// If this creature would die, return it to its owner's hand instead. Until that player's next turn, that player plays with that card revealed in their hand and can't play it.
pub fn card() -> CardDefinition {
    let that_card =
        || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering));
    let its_owner = || PlayerRef::OwnerOf(That::Triggering);
    CardDefinition::creature(
        FIRESTORM_PHOENIX,
        "Firestorm Phoenix",
        "{4}{R}{R}",
        &["Phoenix"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Then(
            Box::new(Instead::ReturnToHand),
            Box::new(Effect::UntilNextTurnOf {
                player: its_owner(),
                effect: Box::new(Effect::grant_player_abilities_to(
                    its_owner(),
                    vec![
                        Ability::Static(StaticAbility::PlayWithCardsRevealed(that_card())),
                        Ability::Static(StaticAbility::CantCast {
                            spells: that_card(),
                            casters: Who::You,
                        }),
                        Ability::Static(StaticAbility::cant_play_lands_matching(
                            Who::You,
                            that_card(),
                        )),
                    ],
                )),
            }),
        ),
    }))
}
