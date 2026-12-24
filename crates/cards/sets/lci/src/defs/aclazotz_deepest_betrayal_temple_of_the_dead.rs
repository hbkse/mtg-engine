use crate::helpers::*;
use crate::ids::ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Aclazotz, Deepest Betrayal: Flying, lifelink
// Whenever Aclazotz attacks, each opponent discards a card. For each opponent who can't, you draw a card.
// Whenever an opponent discards a land card, create a 1/1 black Bat creature token with flying.
// When Aclazotz dies, return it to the battlefield tapped and transformed under its owner's control.
// // Temple of the Dead: (Transforms from Aclazotz, Deepest Betrayal.)
// {T}: Add {B}.
// {2}{B}, {T}: Transform this land. Activate only if a player has one or fewer cards in hand and only as a sorcery.
pub fn card() -> CardDefinition {
    let hand_of = |player: ControllerFilter| count(ObjectFilter::card_in_hand().owned_by(player));
    CardDefinition::creature(
        ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD,
        "Aclazotz, Deepest Betrayal",
        "{3}{B}{B}",
        &["Bat", "God"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: hand_of(ControllerFilter::ThatPlayer),
                        n: 1,
                    },
                    discard_for(1, PlayerRef::ThatPlayer),
                    Effect::draw(1),
                )),
            },
        )
        .with_text("Whenever Aclazotz attacks, each opponent discards a card. For each opponent who can't, you draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::Opponent)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
            ),
            vec![],
            Effect::create_tokens(token("lci", token_ids::BAT_1_1_BLACK), 1),
        )
        .with_text("Whenever an opponent discards a land card, create a 1/1 black Bat creature token with flying."),
    )
    .with_ability(
        Ability::when_dies(
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::OwnerOfThis, None)
                .tapped(),
        )
        .with_text("When Aclazotz dies, return it to the battlefield tapped and transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::land(
            ACLAZOTZ_DEEPEST_BETRAYAL_TEMPLE_OF_THE_DEAD,
            "Temple of the Dead",
        )
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(temple_transform(
            "{2}{B}",
            Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: hand_of(ControllerFilter::ThatPlayer),
                    n: 2,
                }))),
            },
            "{2}{B}, {T}: Transform this land. Activate only if a player has one or fewer cards in hand and only as a sorcery.",
        )),
    )
}
