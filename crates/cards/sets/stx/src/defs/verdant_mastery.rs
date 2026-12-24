use crate::helpers::*;
use crate::ids::VERDANT_MASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Verdant Mastery: You may pay {3}{G} rather than pay this spell's mana cost.
// Search your library for up to four basic land cards and reveal them. Put one of them onto the battlefield tapped under an opponent's control if the {3}{G} cost was paid. Put two of them onto the battlefield tapped under your control and the rest into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    let pick = |n: i32| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter: found(),
        count: Amount::Fixed(n),
        add_to_chosen: false,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::sorcery(VERDANT_MASTERY, "Verdant Mastery", "{5}{G}")
        .with_ability(Ability::alternative_cost(cost("{3}{G}")))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library(),
                    4,
                    CardDestination::Stay,
                )
                .without_shuffle()
                .named("found"),
                Effect::when(
                    Condition::AlternativeCostPaid(
                        mtg_engine_core::action::AlternativeCost::Printed,
                    ),
                    Effect::seq(vec![
                        pick(1).named("chosen"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: Some(PlayerRef::EachOpponent),
                            attached_to: None,
                        },
                    ]),
                ),
                pick(2).named("picked"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("picked"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
                Effect::ReturnToHand(Objects::Matching(found())),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
}
